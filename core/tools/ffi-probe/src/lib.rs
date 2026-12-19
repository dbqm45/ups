//! Prototype for DEV-02: core port traits implemented on the platform side through UniFFI
//! foreign traits, with adapters back to the core traits. Never shipped; see `spec/decisions.md`.
//!
//! The crate root holds only the generated scaffolding (DEV-04); everything else lives in
//! modules that forbid unsafe code. The scaffolding spells some paths in full, which the
//! workspace `unused_qualifications` lint would reject; attributes on the macro call are
//! ignored, so the allowance is crate-wide.

#![allow(unused_qualifications)]

mod adapters;

pub use adapters::*;

uniffi::include_scaffolding!("probe");
