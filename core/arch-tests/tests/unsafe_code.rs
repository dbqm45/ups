//! `unsafe` is forbidden in the core, except in the two crates that will need it for FFI and
//! for zeroization of secret memory; there it is denied and must be allowed locally, per item,
//! with a justification.

use std::fs;
use std::path::Path;

const UNSAFE_DENIED: &[&str] = &["ups-crypto", "ups-ffi"];

#[test]
fn every_core_crate_declares_its_unsafe_policy() {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut checked = 0;
    for entry in fs::read_dir(&core).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_str().unwrap().to_owned();
        let lib = dir.join("src/lib.rs");
        if !name.starts_with("ups-") || !lib.exists() {
            continue;
        }
        let source = fs::read_to_string(&lib).unwrap();
        let expected = if UNSAFE_DENIED.contains(&name.as_str()) {
            "#![deny(unsafe_code)]"
        } else {
            "#![forbid(unsafe_code)]"
        };
        assert!(
            source.lines().any(|l| l.trim() == expected),
            "{name}/src/lib.rs must contain `{expected}`"
        );
        checked += 1;
    }
    assert!(
        checked >= 10,
        "expected at least 10 core crates, found {checked}"
    );
}
