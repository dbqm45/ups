//! Generates the UniFFI scaffolding from `src/probe.udl`.

// A build script reports failure by panicking; there is no caller to return an error to.
#![allow(clippy::unwrap_used)]

fn main() {
    uniffi::generate_scaffolding("src/probe.udl").unwrap();
}
