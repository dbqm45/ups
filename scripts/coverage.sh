#!/usr/bin/env bash
# Branch coverage of the crates with the 90% target of spec §11.5: ups-crypto, ups-policy,
# ups-dbar. Prints a per-file table, writes core/target/coverage/lcov.info and fails when total
# branch coverage is below COVERAGE_MIN_BRANCHES (default 90). Crates without branches pass.
#
# Branch coverage is unstable in rustc, so this uses a pinned nightly with llvm-tools-preview.
# Needs cargo-llvm-cov.
set -euo pipefail
toolchain="${COVERAGE_TOOLCHAIN:-nightly-2026-12-15}"
min="${COVERAGE_MIN_BRANCHES:-90}"
crates=(-p ups-crypto -p ups-policy -p ups-dbar)
# The AWS-LC shim's remaining branches handle allocation and library failures that tests cannot
# trigger; the shim is verified by ACVP vectors instead (DEV-08, DEV-10).
ignore=(--ignore-filename-regex 'ups-crypto/src/aws_lc_ext\.rs$')
cd "$(dirname "$0")/../core"

rustup toolchain install "$toolchain" --profile minimal -c llvm-tools-preview >/dev/null
cov() { cargo "+$toolchain" llvm-cov "$@"; }

cov clean --workspace
cov --no-report --branch --locked "${crates[@]}"
cov report --branch --summary-only "${ignore[@]}"
mkdir -p target/coverage
cov report --branch "${ignore[@]}" --lcov --output-path target/coverage/lcov.info
cov report --branch "${ignore[@]}" --json --summary-only --output-path target/coverage/summary.json

python3 - "$min" target/coverage/summary.json <<'PY'
import json, sys
minimum = float(sys.argv[1])
branches = json.load(open(sys.argv[2]))["data"][0]["totals"]["branches"]
count, covered = branches["count"], branches["covered"]
if count == 0:
    print("branch coverage: no branches yet")
    sys.exit(0)
percent = 100.0 * covered / count
print(f"branch coverage: {covered}/{count} = {percent:.2f}% (minimum {minimum:g}%)")
sys.exit(0 if percent >= minimum else 1)
PY
