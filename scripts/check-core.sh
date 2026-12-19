#!/usr/bin/env bash
# Runs the same checks as CI on the Rust core: formatting, clippy with warnings as errors, tests.
set -euo pipefail
cd "$(dirname "$0")/../core"
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
