#!/usr/bin/env bash
# Checks that the core facade builds reproducibly: the committed revision is exported into two
# directories at different paths, each is built in release mode with its own target directory,
# and the resulting libraries must be byte-identical (spec §2.4 rule 8).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
rev="${1:-HEAD}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

for side in first second-build; do
  mkdir -p "$work/$side"
  git -C "$root" archive "$rev" core rustfmt.toml | tar -x -C "$work/$side"
  (cd "$work/$side/core" && cargo build --quiet --locked --release -p ups-ffi)
done

status=0
for lib in libups_ffi.a libups_ffi.so; do
  a="$(sha256sum "$work/first/core/target/release/$lib" | cut -d' ' -f1)"
  b="$(sha256sum "$work/second-build/core/target/release/$lib" | cut -d' ' -f1)"
  if [ "$a" = "$b" ]; then
    echo "$lib: identical ($a)"
  else
    echo "$lib: builds differ ($a vs $b)" >&2
    status=1
  fi
done
exit "$status"
