//! Platform ports for I/O shared by core crates: storage, HTTP, alarm relay, clock.
//!
//! The core performs no I/O on its own (spec §2). Every effect on the outside world goes through
//! a trait defined here or in a crate that owns the concept (`ups-keys` for hardware keys and the
//! token, `ups-dbar` for integrity signals). The platform implements the traits; tests use the
//! doubles from `ups-testkit`.
//!
//! Async methods are declared as `fn … -> impl Future<Output = …> + Send` so that core code can
//! be generic over ports and still run on a multi-threaded executor. Implementations may simply
//! write `async fn`.

#![forbid(unsafe_code)]

mod error;
mod http;
mod relay;
mod storage;
mod time;

pub use error::{PortError, PortResult};
pub use http::{HttpMethod, HttpPort, HttpRequest, HttpResponse};
pub use relay::{ChannelId, RelayPort};
pub use storage::{BlobPath, BlobStore, FileProtection};
pub use time::{Clock, Timestamp};
