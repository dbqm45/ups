#!/usr/bin/env bash
# Checks the token simulator: formatting, clippy with warnings as errors, tests, and
# cargo-deny when it is installed.
set -euo pipefail
cd "$(dirname "$0")/../token-sim"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
if command -v cargo-deny >/dev/null; then
  cargo deny --locked check
fi
