//! Foreign-trait definitions matching `src/probe.udl` and adapters from them to the core ports.

#![forbid(unsafe_code)]

use std::future::Future;
use std::sync::Arc;

use ups_ports::{
    BlobPath, BlobStore, FileProtection, HttpMethod, HttpPort, HttpRequest, HttpResponse,
    PortError, PortResult,
};

/// Error crossing the FFI boundary in both directions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortFailure {
    /// The user dismissed a system sheet.
    UserCancelled,
    /// Transport failure.
    Network {
        /// Description without secrets.
        message: String,
    },
    /// Storage failure.
    Storage {
        /// Description without secrets.
        message: String,
    },
    /// Anything else, including a foreign callback that failed unexpectedly.
    Internal {
        /// Description without secrets.
        message: String,
    },
}

impl std::fmt::Display for PortFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserCancelled => f.write_str("user cancelled"),
            Self::Network { message } => write!(f, "network: {message}"),
            Self::Storage { message } => write!(f, "storage: {message}"),
            Self::Internal { message } => write!(f, "internal: {message}"),
        }
    }
}

impl std::error::Error for PortFailure {}

/// A foreign implementation raised an error that is not a `PortFailure` (or panicked).
impl From<uniffi::UnexpectedUniFFICallbackError> for PortFailure {
    fn from(e: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Internal { message: e.reason }
    }
}

impl From<PortFailure> for PortError {
    fn from(e: PortFailure) -> Self {
        match e {
            PortFailure::UserCancelled => Self::UserCancelled,
            PortFailure::Network { message } => Self::Network(message),
            PortFailure::Storage { message } => Self::Storage(message),
            PortFailure::Internal { message } => Self::Internal(message),
        }
    }
}

impl From<PortError> for PortFailure {
    fn from(e: PortError) -> Self {
        match e {
            PortError::UserCancelled => Self::UserCancelled,
            PortError::Network(message) => Self::Network { message },
            PortError::Storage(message) => Self::Storage { message },
            PortError::Internal(message) => Self::Internal { message },
            other => Self::Internal {
                message: other.to_string(),
            },
        }
    }
}

/// File protection class as seen by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protection {
    /// `NSFileProtectionComplete`.
    Complete,
    /// `NSFileProtectionCompleteUntilFirstUserAuthentication`.
    CompleteUntilFirstUserAuthentication,
}

/// One HTTP header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Header name.
    pub name: String,
    /// Header value.
    pub value: String,
}

/// HTTP request as seen by the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequestFfi {
    /// `GET`, `POST` or `PUT`.
    pub method: String,
    /// Absolute URL.
    pub url: String,
    /// Headers in order.
    pub headers: Vec<Header>,
    /// Body.
    pub body: Vec<u8>,
}

/// HTTP response as seen by the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponseFfi {
    /// Status code.
    pub status: u16,
    /// Headers in order.
    pub headers: Vec<Header>,
    /// Body.
    pub body: Vec<u8>,
}

// Foreign traits declared in `src/probe.udl` with `[Trait, WithForeign]`. In UDL mode UniFFI
// checks these definitions against the UDL; `trait_interface` adds the hidden method that lets a
// foreign object cross back to the platform, and async methods need `async_trait`, whose futures
// are boxed and `Send`.

/// Synchronous port implemented by the platform (mirrors [`BlobStore`]).
#[uniffi::trait_interface]
pub trait BlobStorePort: Send + Sync {
    /// Reads a blob.
    fn read(&self, path: String) -> Result<Option<Vec<u8>>, PortFailure>;
    /// Writes a blob atomically.
    fn write_atomic(
        &self,
        path: String,
        data: Vec<u8>,
        protection: Protection,
    ) -> Result<(), PortFailure>;
    /// Lists blobs under a prefix.
    fn list(&self, prefix: String) -> Result<Vec<String>, PortFailure>;
    /// Deletes a blob.
    fn delete(&self, path: String) -> Result<(), PortFailure>;
}

/// Asynchronous port implemented by the platform (mirrors [`HttpPort`]).
#[uniffi::trait_interface]
#[async_trait::async_trait]
pub trait HttpPortFfi: Send + Sync {
    /// Sends one request.
    async fn send(&self, request: HttpRequestFfi) -> Result<HttpResponseFfi, PortFailure>;
}

/// Shape of `KeyProviderB`. UniFFI 0.33 cannot return a foreign object from a foreign *async*
/// method (the generated future is not general enough over the `dyn` lifetime, with UDL and
/// with proc macros alike), so opening is split: `open_session` returns the session object at
/// once and the session's async `connect` waits for the token (DEV-02).
#[uniffi::trait_interface]
pub trait TokenProviderPort: Send + Sync {
    /// Starts the NFC session (shows the system sheet) and returns its handle.
    fn open_session(&self) -> Result<Arc<dyn TokenSessionPort>, PortFailure>;
}

/// Shape of `TokenSession`: releasing the object ends the session.
#[uniffi::trait_interface]
#[async_trait::async_trait]
pub trait TokenSessionPort: Send + Sync {
    /// Waits until a token is in the field and the FIDO applet is selected.
    async fn connect(&self) -> Result<(), PortFailure>;
    /// One exchange inside the session.
    async fn exchange(&self, request: Vec<u8>) -> Result<Vec<u8>, PortFailure>;
}

/// [`BlobStore`] backed by a foreign implementation.
pub struct ForeignBlobStore(pub Arc<dyn BlobStorePort>);

impl BlobStore for ForeignBlobStore {
    fn read(&self, path: &BlobPath) -> PortResult<Option<Vec<u8>>> {
        Ok(self.0.read(path.as_str().to_owned())?)
    }

    fn write_atomic(
        &self,
        path: &BlobPath,
        bytes: &[u8],
        protection: FileProtection,
    ) -> PortResult<()> {
        let protection = match protection {
            FileProtection::Complete => Protection::Complete,
            FileProtection::UntilFirstUserAuthentication => {
                Protection::CompleteUntilFirstUserAuthentication
            }
        };
        Ok(self
            .0
            .write_atomic(path.as_str().to_owned(), bytes.to_vec(), protection)?)
    }

    fn list(&self, prefix: &str) -> PortResult<Vec<BlobPath>> {
        self.0
            .list(prefix.to_owned())?
            .into_iter()
            .map(BlobPath::new)
            .collect()
    }

    fn delete(&self, path: &BlobPath) -> PortResult<()> {
        Ok(self.0.delete(path.as_str().to_owned())?)
    }
}

/// [`HttpPort`] backed by a foreign implementation. The impl only compiles because the futures
/// UniFFI returns for foreign async methods are `Send`, as DEV-02 requires.
pub struct ForeignHttp(pub Arc<dyn HttpPortFfi>);

impl HttpPort for ForeignHttp {
    async fn send(&self, request: HttpRequest) -> PortResult<HttpResponse> {
        let method = match request.method {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
        };
        let response = self
            .0
            .send(HttpRequestFfi {
                method: method.to_owned(),
                url: request.url,
                headers: request
                    .headers
                    .into_iter()
                    .map(|(name, value)| Header { name, value })
                    .collect(),
                body: request.body,
            })
            .await?;
        Ok(HttpResponse {
            status: response.status,
            headers: response
                .headers
                .into_iter()
                .map(|h| (h.name, h.value))
                .collect(),
            body: response.body,
        })
    }
}

/// Probe-local copy of the `KeyProviderB` / `TokenSession` shape (DEV-02), so the generic code
/// below is written exactly like core code over the real traits.
pub trait Provider: Send + Sync {
    /// Session type.
    type Session: Session;
    /// Opens a session.
    fn open_session(&self) -> impl Future<Output = PortResult<Self::Session>> + Send;
}

/// See [`Provider`].
pub trait Session: Send {
    /// One exchange.
    fn exchange(&mut self, request: Vec<u8>) -> impl Future<Output = PortResult<Vec<u8>>> + Send;
}

/// [`Provider`] backed by a foreign implementation.
pub struct ForeignProvider(pub Arc<dyn TokenProviderPort>);

/// [`Session`] backed by a foreign object; dropping it releases the foreign object.
pub struct ForeignSession(Arc<dyn TokenSessionPort>);

impl Provider for ForeignProvider {
    type Session = ForeignSession;

    async fn open_session(&self) -> PortResult<ForeignSession> {
        let session = ForeignSession(self.0.open_session()?);
        session.0.connect().await?;
        Ok(session)
    }
}

impl Session for ForeignSession {
    async fn exchange(&mut self, request: Vec<u8>) -> PortResult<Vec<u8>> {
        Ok(self.0.exchange(request).await?)
    }
}

/// Core-style generic code over [`BlobStore`].
fn roundtrip(store: &impl BlobStore, path: &BlobPath, data: &[u8]) -> PortResult<Option<Vec<u8>>> {
    store.write_atomic(path, data, FileProtection::Complete)?;
    let listed = store.list(path.as_str())?;
    if !listed.contains(path) {
        return Err(PortError::Storage("written blob not listed".into()));
    }
    let read = store.read(path)?;
    store.delete(path)?;
    Ok(read)
}

/// Core-style generic code over [`HttpPort`].
async fn status_of(http: &impl HttpPort, url: String) -> PortResult<u16> {
    let response = http
        .send(HttpRequest {
            method: HttpMethod::Get,
            url,
            headers: vec![("accept".into(), "application/json".into())],
            body: vec![],
        })
        .await?;
    Ok(response.status)
}

/// Core-style generic code over the provider shape: all calls in one session.
async fn exchange_in_one_session(
    provider: &impl Provider,
    request: Vec<u8>,
    calls: u32,
) -> PortResult<Vec<u8>> {
    let mut session = provider.open_session().await?;
    let mut last = Vec::new();
    for _ in 0..calls {
        last = session.exchange(request.clone()).await?;
    }
    Ok(last)
    // `session` is dropped here: the foreign object is released and the NFC sheet closes.
}

/// Compile-time check that a future can run on a multi-threaded executor (DEV-02).
fn assert_send<F: Future + Send>(f: F) -> F {
    f
}

/// Exported: see `src/probe.udl`.
pub fn blob_roundtrip(
    store: Arc<dyn BlobStorePort>,
    path: String,
    data: Vec<u8>,
) -> Result<Option<Vec<u8>>, PortFailure> {
    let path = BlobPath::new(path)?;
    Ok(roundtrip(&ForeignBlobStore(store), &path, &data)?)
}

/// Exported: see `src/probe.udl`.
pub async fn http_status(http: Arc<dyn HttpPortFfi>, url: String) -> Result<u16, PortFailure> {
    let http = ForeignHttp(http);
    Ok(assert_send(status_of(&http, url)).await?)
}

/// Exported: see `src/probe.udl`.
pub async fn token_exchange(
    provider: Arc<dyn TokenProviderPort>,
    request: Vec<u8>,
    calls: u32,
) -> Result<Vec<u8>, PortFailure> {
    let provider = ForeignProvider(provider);
    Ok(assert_send(exchange_in_one_session(&provider, request, calls)).await?)
}
