use std::future::Future;

use crate::PortResult;

/// HTTP method used by the core's protocol clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    /// `GET`
    Get,
    /// `POST`
    Post,
    /// `PUT`
    Put,
}

/// Request built by the core (OpenID4VCI, OpenID4VP, WebAuthn rebind, status lists).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// HTTP method.
    pub method: HttpMethod,
    /// Absolute `https://` URL.
    pub url: String,
    /// Header names and values, in order.
    pub headers: Vec<(String, String)>,
    /// Request body; empty for `GET`.
    pub body: Vec<u8>,
}

/// Response returned by the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// Header names and values, in order.
    pub headers: Vec<(String, String)>,
    /// Response body.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// First value of a header, compared case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// HTTP port (spec §7.3, `HttpPort`).
///
/// The iOS adapter uses `URLSession` with TLS 1.3 only, certificate pinning for the test services
/// and no telemetry (spec §2.3). Non-2xx statuses are returned as responses, not errors; only
/// transport failures are [`crate::PortError::Network`].
pub trait HttpPort: Send + Sync {
    /// Sends one request.
    fn send(&self, request: HttpRequest) -> impl Future<Output = PortResult<HttpResponse>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_lookup_ignores_case() {
        let r = HttpResponse {
            status: 200,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: vec![],
        };
        assert_eq!(r.header("content-type"), Some("application/json"));
        assert_eq!(r.header("x-missing"), None);
    }
}
