//! Software doubles of the platform ports for unit and integration tests (CI, simulator).
//!
//! Secure Enclave, NFC and App Attest do not work in the simulator, so test levels U and I run
//! the core against these doubles (spec §10.3, §11). Only use this crate as a
//! `[dev-dependencies]` entry; an architecture test rejects it as a normal dependency.

#![forbid(unsafe_code)]

mod block_on;
mod clock;
mod http;
mod relay;
mod signals;
mod storage;

pub use block_on::block_on;
pub use clock::ManualClock;
pub use http::{ScriptedHttp, response};
pub use relay::{MemoryRelay, RelayEvent};
pub use signals::InjectedSignalSource;
pub use storage::{DirBlobStore, MemoryBlobStore};
