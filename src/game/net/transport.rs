//! A hub ticket includes the match process's short-lived certificate. Each QUIC
//! connection owns one seat, independent of addresses and NAT rebinding.
use std::{
    io,
    net::{SocketAddr, UdpSocket},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Peer {
    Lan(SocketAddr),
    Connection(u64),
}
pub(super) enum Wire {
    Lan(UdpSocket),
    #[cfg(not(target_arch = "wasm32"))]
    Secure(native::Secure),
}

impl Wire {
    pub fn bind(address: &str, online: bool) -> io::Result<(Self, Vec<u8>)> {
        if !online {
            let socket = UdpSocket::bind(address)?;
            socket.set_nonblocking(true)?;
            return Ok((Self::Lan(socket), Vec::new()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        return native::server(address).map_err(io::Error::other);
        #[cfg(target_arch = "wasm32")]
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn connect(address: SocketAddr, certificate: Vec<u8>) -> Result<Self, String> {
        #[cfg(not(target_arch = "wasm32"))]
        return native::client(address, certificate).map_err(|e| e.to_string());
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (address, certificate);
            Err("Online play requires the native client".into())
        }
    }

    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, Peer)> {
        match self {
            Self::Lan(socket) => socket.recv_from(buf).map(|(n, a)| (n, Peer::Lan(a))),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Secure(wire) => {
                let (id, bytes) = wire
                    .rx
                    .lock()
                    .unwrap()
                    .try_recv()
                    .map_err(|_| io::ErrorKind::WouldBlock)?;
                buf[..bytes.len()].copy_from_slice(&bytes);
                Ok((bytes.len(), Peer::Connection(id)))
            }
        }
    }
    pub fn send_to(&self, data: &[u8], peer: Peer) {
        match (self, peer) {
            (Self::Lan(socket), Peer::Lan(addr)) => {
                let _ = socket.send_to(data, addr);
            }
            #[cfg(not(target_arch = "wasm32"))]
            (Self::Secure(wire), Peer::Connection(id)) => wire.send(id, data),
            _ => {}
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::super::proto::{encode, ClientMessage, ServerMessage, MAX_DATAGRAM};
    use super::Wire;
    use quinn::{ClientConfig, Connection, Endpoint, ServerConfig};
    use std::{
        collections::HashMap,
        net::{SocketAddr, ToSocketAddrs},
        sync::{
            mpsc::{sync_channel, Receiver},
            Arc, Mutex,
        },
    };
    use tokio::{
        runtime::{Builder, Runtime},
        sync::Semaphore,
    };
    use ureq::rustls::{
        pki_types::{CertificateDer, PrivatePkcs8KeyDer},
        RootCertStore,
    };
    type Error = Box<dyn std::error::Error + Send + Sync>;
    const NAME: &str = "match.open-strike.invalid";

    struct Link {
        conn: Connection,
        writes: Arc<Semaphore>,
    }
    pub(in crate::game::net) struct Secure {
        pub(super) rx: Mutex<Receiver<(u64, Vec<u8>)>>,
        peers: Arc<Mutex<HashMap<u64, Link>>>,
        rt: Runtime,
    }
    impl Secure {
        fn new() -> Result<(Self, std::sync::mpsc::SyncSender<(u64, Vec<u8>)>), Error> {
            let (tx, rx) = sync_channel(512);
            let rt = Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?;
            Ok((
                Self {
                    rx: Mutex::new(rx),
                    peers: Arc::default(),
                    rt,
                },
                tx,
            ))
        }
        pub(super) fn send(&self, id: u64, data: &[u8]) {
            let peers = self.peers.lock().unwrap();
            let Some(link) = peers.get(&id) else { return };
            if id == 0 {
                // Input fits in one datagram. A late input needn't delay the next.
                let _ = link.conn.send_datagram(data.to_vec().into());
                return;
            }
            // A snapshot may exceed the path MTU. Use one independent stream
            // per update and bound writes to a slow or disconnected receiver.
            let Ok(permit) = link.writes.clone().try_acquire_owned() else {
                return;
            };
            let conn = link.conn.clone();
            let data = data.to_vec();
            self.rt.spawn(async move {
                let _permit = permit;
                if let Ok(mut stream) = conn.open_uni().await {
                    if stream.write_all(&data).await.is_ok() {
                        let _ = stream.finish();
                    }
                }
            });
        }
    }

    pub(super) fn server(address: &str) -> Result<(Wire, Vec<u8>), Error> {
        let pair = rcgen::generate_simple_self_signed(vec![NAME.into()])?;
        let cert = pair.cert.der().clone();
        let key = PrivatePkcs8KeyDer::from(pair.key_pair.serialize_der());
        let mut config = ServerConfig::with_single_cert(vec![cert.clone()], key.into())?;
        let mut limits = quinn::TransportConfig::default();
        limits
            .max_concurrent_uni_streams(0u8.into())
            .max_concurrent_bidi_streams(0u8.into());
        config.transport_config(Arc::new(limits));
        let (wire, tx) = Secure::new()?;
        let bind = address
            .to_socket_addrs()?
            .find(SocketAddr::is_ipv4)
            .ok_or("No IPv4 bind address")?;
        let endpoint = {
            let _guard = wire.rt.enter();
            Endpoint::server(config, bind)?
        };
        let peers = wire.peers.clone();
        wire.rt.spawn(async move {
            let mut id = 0u64;
            while let Some(incoming) = endpoint.accept().await {
                if endpoint.open_connections() > 64 {
                    incoming.refuse();
                    continue;
                }
                id += 1;
                let tx = tx.clone();
                let peers = peers.clone();
                tokio::spawn(async move {
                    let Ok(conn) = incoming.await else { return };
                    peers.lock().unwrap().insert(
                        id,
                        Link {
                            conn: conn.clone(),
                            writes: Arc::new(Semaphore::new(8)),
                        },
                    );
                    while let Ok(data) = conn.read_datagram().await {
                        if data.len() <= 1200 {
                            let _ = tx.try_send((id, data.to_vec()));
                        }
                    }
                    peers.lock().unwrap().remove(&id);
                    let _ = tx.try_send((id, encode(&ClientMessage::Leave)));
                });
            }
        });
        Ok((Wire::Secure(wire), cert.to_vec()))
    }

    pub(super) fn client(address: SocketAddr, certificate: Vec<u8>) -> Result<Wire, Error> {
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from(certificate))?;
        let config = ClientConfig::with_root_certificates(Arc::new(roots))?;
        let (wire, tx) = Secure::new()?;
        let mut endpoint = {
            let _guard = wire.rt.enter();
            Endpoint::client("0.0.0.0:0".parse()?)?
        };
        endpoint.set_default_client_config(config);
        let peers = wire.peers.clone();
        wire.rt.spawn(async move {
            let connect = async {
                let connecting = endpoint.connect(address, NAME)?;
                Ok::<_, Error>(connecting.await?)
            };
            let conn = match connect.await {
                Ok(conn) => conn,
                Err(_) => {
                    let _ = tx.try_send((
                        0,
                        encode(&ServerMessage::Rejected {
                            reason: "Secure match connection failed".into(),
                        }),
                    ));
                    return;
                }
            };
            peers.lock().unwrap().insert(
                0,
                Link {
                    conn: conn.clone(),
                    writes: Arc::new(Semaphore::new(0)),
                },
            );
            let reads = Arc::new(Semaphore::new(32));
            while let Ok(mut stream) = conn.accept_uni().await {
                let permit = reads.clone().acquire_owned().await.unwrap();
                let tx = tx.clone();
                tokio::spawn(async move {
                    let _permit = permit;
                    if let Ok(bytes) = stream.read_to_end(MAX_DATAGRAM).await {
                        let _ = tx.try_send((0, bytes));
                    }
                });
            }
            peers.lock().unwrap().remove(&0);
        });
        Ok(Wire::Secure(wire))
    }
}
