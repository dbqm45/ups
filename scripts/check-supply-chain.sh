#!/usr/bin/env bash
# Dependency review of the Rust core (spec §2.4 rule 8): advisories, licenses, bans and sources
# with cargo-deny, audits with cargo-vet. Needs: cargo install --locked cargo-deny cargo-vet
set -euo pipefail
cd "$(dirname "$0")/../core"
cargo deny --locked check
cargo vet --locked
