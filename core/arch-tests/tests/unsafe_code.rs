//! `unsafe` is forbidden in the core. Exceptions:
//! - `ups-crypto` denies it instead, and only its AWS-LC shim `src/aws_lc_ext.rs` (DEV-10) may
//!   allow it;
//! - `ups-ffi` hosts the UniFFI-generated FFI boundary at its crate root: the root may contain
//!   no hand-written `unsafe`, and every other module of the crate forbids it.

// Test helpers: an unreadable source tree should abort the test loudly.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn has_line(source: &str, line: &str) -> bool {
    source.lines().any(|l| l.trim() == line)
}

fn code_lines(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("//"))
}

fn check_ffi(dir: &Path) {
    let lib = dir.join("src/lib.rs");
    let root = fs::read_to_string(&lib).unwrap();
    assert!(
        root.contains("uniffi::include_scaffolding!"),
        "ups-ffi/src/lib.rs must include the UniFFI scaffolding"
    );
    assert!(
        !code_lines(&root).any(|l| l.contains("unsafe")),
        "ups-ffi/src/lib.rs must not contain hand-written unsafe code"
    );
    let mut files = Vec::new();
    rust_files(&dir.join("src"), &mut files);
    for file in files.iter().filter(|f| **f != lib) {
        let source = fs::read_to_string(file).unwrap();
        assert!(
            has_line(&source, "#![forbid(unsafe_code)]"),
            "{} must contain `#![forbid(unsafe_code)]`",
            file.display()
        );
    }
}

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
        checked += 1;
        if name == "ups-ffi" {
            check_ffi(&dir);
            continue;
        }
        let expected = if name == "ups-crypto" {
            "#![deny(unsafe_code)]"
        } else {
            "#![forbid(unsafe_code)]"
        };
        let source = fs::read_to_string(&lib).unwrap();
        assert!(
            has_line(&source, expected),
            "{name}/src/lib.rs must contain `{expected}`"
        );
    }
    assert!(
        checked >= 12,
        "expected at least 12 core crates, found {checked}"
    );
}

#[test]
fn only_the_aws_lc_shim_uses_unsafe_in_ups_crypto() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ups-crypto/src");
    let shim = dir.join("aws_lc_ext.rs");
    let mut files = Vec::new();
    rust_files(&dir, &mut files);
    for file in files.iter().filter(|f| **f != shim) {
        let source = fs::read_to_string(file).unwrap();
        assert!(
            !code_lines(&source).any(|l| {
                [
                    "unsafe {",
                    "unsafe fn",
                    "unsafe impl",
                    "unsafe extern",
                    "allow(unsafe_code)",
                ]
                .iter()
                .any(|p| l.contains(p))
            }),
            "{} must not contain unsafe code; only ups-crypto/src/aws_lc_ext.rs may (DEV-10)",
            file.display()
        );
    }
}
