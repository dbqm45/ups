//! Shared server setup of the UPS test services (spec §2.5): TLS 1.3 only, a health endpoint
//! and configuration from environment variables.
//!
//! The `tls12` feature of rustls is compiled in only so that tests can prove a TLS 1.2 client is
//! rejected (spec A-16, TA-46); the server configuration enables TLS 1.3 alone.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::routing::get;
use axum::{Json, Router};
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use serde::Serialize;

/// Version of the services, from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runtime configuration of one service, read from environment variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceConfig {
    /// Address to listen on (`UPS_LISTEN`, default `0.0.0.0:8443`).
    pub listen: SocketAddr,
    /// PEM certificate chain (`UPS_TLS_CERT`).
    pub cert: PathBuf,
    /// PEM private key (`UPS_TLS_KEY`).
    pub key: PathBuf,
}

impl ServiceConfig {
    /// Reads the configuration through `var`, so tests need not touch the process environment.
    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let listen = var("UPS_LISTEN").unwrap_or_else(|| "0.0.0.0:8443".into());
        let listen = listen
            .parse()
            .map_err(|e| format!("UPS_LISTEN={listen:?}: {e}"))?;
        let path = |name: &str| {
            var(name)
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} is not set"))
        };
        Ok(Self {
            listen,
            cert: path("UPS_TLS_CERT")?,
            key: path("UPS_TLS_KEY")?,
        })
    }

    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Self, String> {
        Self::from_vars(|name| std::env::var(name).ok())
    }
}

/// Body of `GET /health`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Health {
    /// Service name, e.g. `demo-issuer`.
    pub service: &'static str,
    /// Always `ok` when the service answers.
    pub status: &'static str,
    /// Service version.
    pub version: &'static str,
}

/// Router with `GET /health` for the named service; services merge their own routes into it.
pub fn base_router(service: &'static str) -> Router {
    Router::new().route(
        "/health",
        get(move || async move {
            Json(Health {
                service,
                status: "ok",
                version: VERSION,
            })
        }),
    )
}

/// TLS server configuration: TLS 1.3 only, with the aws-lc-rs provider, whose default key
/// exchange groups include the hybrid X25519MLKEM768 (spec §4.1, TA-52). ALPN offers HTTP/2
/// and HTTP/1.1.
pub fn tls_config(
    cert_chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
) -> Result<ServerConfig, String> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("TLS protocol versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(cert_chain, key)
        .map_err(|e| format!("TLS certificate: {e}"))?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(config)
}

/// Loads the PEM certificate chain and key named in `config`.
pub fn load_tls(config: &ServiceConfig) -> Result<ServerConfig, String> {
    let certs = CertificateDer::pem_file_iter(&config.cert)
        .and_then(|it| it.collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("{}: {e}", config.cert.display()))?;
    let key = PrivateKeyDer::from_pem_file(&config.key)
        .map_err(|e| format!("{}: {e}", config.key.display()))?;
    tls_config(certs, key)
}

/// Runs a service until Ctrl-C: reads configuration, loads TLS and serves `router`.
pub async fn run(service: &'static str, router: Router) -> Result<(), String> {
    let config = ServiceConfig::from_env()?;
    let tls = axum_server::tls_rustls::RustlsConfig::from_config(Arc::new(load_tls(&config)?));
    let handle = axum_server::Handle::new();
    let shutdown = handle.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        shutdown.graceful_shutdown(Some(std::time::Duration::from_secs(5)));
    });
    eprintln!("{service} {VERSION} listening on https://{}", config.listen);
    axum_server::bind_rustls(config.listen, tls)
        .handle(handle)
        .serve(router.into_make_service())
        .await
        .map_err(|e| format!("server: {e}"))
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn health_reports_service_and_version() {
        let response = base_router("demo-rp")
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["service"], "demo-rp");
        assert_eq!(json["status"], "ok");
        assert_eq!(json["version"], VERSION);
    }

    #[test]
    fn config_defaults_listen_address_and_requires_tls_files() {
        let vars = |name: &str| match name {
            "UPS_TLS_CERT" => Some("/certs/demo-rp.crt".to_owned()),
            "UPS_TLS_KEY" => Some("/certs/demo-rp.key".to_owned()),
            _ => None,
        };
        let config = ServiceConfig::from_vars(vars).unwrap();
        assert_eq!(config.listen, "0.0.0.0:8443".parse().unwrap());
        assert_eq!(config.cert, PathBuf::from("/certs/demo-rp.crt"));

        let err = ServiceConfig::from_vars(|_| None).unwrap_err();
        assert!(err.contains("UPS_TLS_CERT"));
    }

    #[test]
    fn config_rejects_a_bad_listen_address() {
        let err = ServiceConfig::from_vars(|name| match name {
            "UPS_LISTEN" => Some("nope".into()),
            _ => Some("/x".into()),
        })
        .unwrap_err();
        assert!(err.contains("UPS_LISTEN"));
    }
}
