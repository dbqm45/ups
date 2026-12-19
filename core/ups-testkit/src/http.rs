use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ups_ports::{HttpMethod, HttpPort, HttpRequest, HttpResponse, PortError, PortResult};

/// One scripted answer: requests with this method and URL get `result`.
#[derive(Debug)]
struct Expectation {
    method: HttpMethod,
    url: String,
    result: PortResult<HttpResponse>,
}

#[derive(Debug, Default)]
struct State {
    expectations: VecDeque<Expectation>,
    log: Vec<HttpRequest>,
}

/// HTTP port with scripted answers that records every request it receives.
///
/// Each scripted answer is used once, by the first request with the same method and URL. A
/// request without an answer fails with [`PortError::Network`], so a test notices traffic it did
/// not expect. The log of requests lets tests check what left the device (e.g. that no request
/// carries telemetry or identifiers it should not, spec §2.3).
#[derive(Debug, Default)]
pub struct ScriptedHttp {
    state: Mutex<State>,
}

impl ScriptedHttp {
    /// A port with no scripted answers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Scripts one answer for the next `method` request to `url`.
    pub fn respond(&self, method: HttpMethod, url: impl Into<String>, response: HttpResponse) {
        self.script(method, url.into(), Ok(response));
    }

    /// Scripts one transport failure for the next `method` request to `url`.
    pub fn fail(&self, method: HttpMethod, url: impl Into<String>, error: PortError) {
        self.script(method, url.into(), Err(error));
    }

    /// Every request received so far, in order.
    pub fn requests(&self) -> Vec<HttpRequest> {
        self.lock().log.clone()
    }

    /// Number of scripted answers not used yet; a finished test usually expects zero.
    pub fn pending(&self) -> usize {
        self.lock().expectations.len()
    }

    fn script(&self, method: HttpMethod, url: String, result: PortResult<HttpResponse>) {
        self.lock().expectations.push_back(Expectation {
            method,
            url,
            result,
        });
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl HttpPort for ScriptedHttp {
    async fn send(&self, request: HttpRequest) -> PortResult<HttpResponse> {
        let mut state = self.lock();
        let found = state
            .expectations
            .iter()
            .position(|e| e.method == request.method && e.url == request.url);
        let answer = match found.and_then(|i| state.expectations.remove(i)) {
            Some(e) => e.result,
            None => Err(PortError::Network(format!(
                "no scripted response for {:?} {}",
                request.method, request.url
            ))),
        };
        state.log.push(request);
        answer
    }
}

/// A response with status `status`, no headers and body `body`.
pub fn response(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_on;

    fn get(url: &str) -> HttpRequest {
        HttpRequest {
            method: HttpMethod::Get,
            url: url.into(),
            headers: vec![],
            body: vec![],
        }
    }

    #[test]
    fn answers_once_in_script_order_and_logs_requests() {
        let http = ScriptedHttp::new();
        http.respond(HttpMethod::Get, "https://a/x", response(200, "first"));
        http.respond(HttpMethod::Get, "https://a/x", response(404, ""));
        http.respond(HttpMethod::Get, "https://a/y", response(200, "y"));

        assert_eq!(block_on(http.send(get("https://a/y"))).unwrap().body, b"y");
        assert_eq!(
            block_on(http.send(get("https://a/x"))).unwrap().body,
            b"first"
        );
        assert_eq!(block_on(http.send(get("https://a/x"))).unwrap().status, 404);
        assert_eq!(http.pending(), 0);
        let urls: Vec<_> = http.requests().into_iter().map(|r| r.url).collect();
        assert_eq!(urls, ["https://a/y", "https://a/x", "https://a/x"]);
    }

    #[test]
    fn unexpected_request_and_scripted_failure_are_network_errors() {
        let http = ScriptedHttp::new();
        http.fail(
            HttpMethod::Get,
            "https://a/x",
            PortError::Network("reset".into()),
        );
        assert_eq!(
            block_on(http.send(get("https://a/x"))),
            Err(PortError::Network("reset".into()))
        );
        assert!(matches!(
            block_on(http.send(get("https://a/x"))),
            Err(PortError::Network(_))
        ));
        assert_eq!(http.requests().len(), 2);
    }

    #[test]
    fn method_must_match() {
        let http = ScriptedHttp::new();
        http.respond(HttpMethod::Post, "https://a/x", response(200, ""));
        assert!(block_on(http.send(get("https://a/x"))).is_err());
        assert_eq!(http.pending(), 1);
    }
}
