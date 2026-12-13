//! Match protocol shared by the client and the dedicated server.
pub mod client;
pub mod proto;
pub mod server;

use bevy::prelude::*;

/// Which side of the match protocol this process plays.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NetRole {
    #[default]
    Local,
    Client,
    Server,
}

impl NetRole {
    pub fn is_client(self) -> bool {
        self == NetRole::Client
    }
    pub fn is_server(self) -> bool {
        self == NetRole::Server
    }
    pub fn online(self) -> bool {
        self != NetRole::Local
    }
}

pub fn role_is(role: NetRole) -> impl Fn(Res<NetRole>) -> bool {
    move |current: Res<NetRole>| *current == role
}

mod transport;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn hub_agent(origin: &str, private_server: bool) -> Result<ureq::Agent, String> {
    use ureq::rustls::{
        pki_types::{pem::PemObject, CertificateDer},
        ClientConfig, RootCertStore,
    };
    let url = url::Url::parse(origin).map_err(|e| e.to_string())?;
    let local = match url.host() {
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        Some(url::Host::Domain("localhost")) => true,
        _ => false,
    };
    let internal = private_server && std::env::var("STRIKE_PRIVATE_HTTP").as_deref() == Ok("1");
    if !(url.scheme() == "https" || (url.scheme() == "http" && (local || internal)))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Remote hubs require an HTTPS address".into());
    }
    let mut builder = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(std::time::Duration::from_secs(3))
        .timeout(std::time::Duration::from_secs(if private_server {
            4
        } else {
            60
        }));
    if let Some(file) = std::env::var_os("STRIKE_HUB_CA") {
        let mut roots = RootCertStore::empty();
        for cert in CertificateDer::pem_file_iter(file).map_err(|e| e.to_string())? {
            roots
                .add(cert.map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        }
        builder = builder.tls_config(std::sync::Arc::new(
            ClientConfig::builder()
                .with_root_certificates(roots)
                .with_no_client_auth(),
        ));
    }
    Ok(builder.build())
}
