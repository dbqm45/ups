//! UniFFI facade: the only API visible to platforms.
//!
//! The contract is defined in `src/ups.udl` (spec §7). Functions here never return key
//! material, secrets or attribute values the user is not currently viewing (spec §7.1).
//!
//! `unsafe` policy: the crate root holds only module declarations, re-exports and the code that
//! UniFFI generates from the UDL file. That generated code declares the `extern "C"` FFI
//! boundary (`#[unsafe(no_mangle)]`), which the `unsafe_code` lint flags and which must sit at
//! the crate root, so the lint cannot be denied crate-wide here. Every hand-written module
//! instead starts with `#![forbid(unsafe_code)]`; the architecture tests enforce both rules.

mod api;

pub use api::{API_VERSION, api_version};

uniffi::include_scaffolding!("ups");
