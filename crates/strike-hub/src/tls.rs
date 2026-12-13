//! HTTPS for standalone hubs. A local listener can also sit behind a TLS terminator.
use axum::Router;
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use std::{sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tokio_rustls::{
    rustls::{
        pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer},
        ServerConfig,
    },
    TlsAcceptor,
};

pub fn configured() -> bool {
    std::env::var_os("STRIKE_TLS_CERT").is_some() || std::env::var_os("STRIKE_TLS_KEY").is_some()
}

pub async fn serve(listener: TcpListener, app: Router) {
    if !configured() {
        assert!(
            listener.local_addr().unwrap().ip().is_loopback()
                || std::env::var("STRIKE_PRIVATE_HTTP").as_deref() == Ok("1"),
            "Set STRIKE_TLS_CERT and STRIKE_TLS_KEY, or bind to a loopback address"
        );
        return axum::serve(listener, app).await.unwrap();
    }
    let certs =
        CertificateDer::pem_file_iter(std::env::var("STRIKE_TLS_CERT").expect("STRIKE_TLS_CERT"))
            .expect("open certificate chain")
            .collect::<Result<Vec<_>, _>>()
            .expect("read certificate chain");
    let key =
        PrivateKeyDer::from_pem_file(std::env::var("STRIKE_TLS_KEY").expect("STRIKE_TLS_KEY"))
            .expect("read TLS key");
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("configure HTTPS");
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let slots = Arc::new(tokio::sync::Semaphore::new(512));
    loop {
        let slot = slots.clone().acquire_owned().await.unwrap();
        let Ok((socket, _)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let acceptor = acceptor.clone();
        let service = TowerToHyperService::new(app.clone());
        tokio::spawn(async move {
            let _slot = slot;
            let Ok(Ok(io)) =
                tokio::time::timeout(Duration::from_secs(5), acceptor.accept(socket)).await
            else {
                return;
            };
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(hyper_util::rt::TokioTimer::new())
                .header_read_timeout(Duration::from_secs(10))
                .serve_connection(TokioIo::new(io), service)
                .await;
        });
    }
}
