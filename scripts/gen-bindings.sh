#!/usr/bin/env bash
# Generates platform bindings for ups-ffi from the compiled library (UniFFI library mode).
# Usage: scripts/gen-bindings.sh [swift|kotlin|python ...]   (default: swift kotlin)
# Output: core/target/bindings/<language>/ (not committed; regenerate after changing the UDL).
set -euo pipefail
cd "$(dirname "$0")/../core"
languages=("$@")
[ ${#languages[@]} -eq 0 ] && languages=(swift kotlin)

cargo build --locked -p ups-ffi
case "$(uname -s)" in
  Darwin) lib=target/debug/libups_ffi.dylib ;;
  *) lib=target/debug/libups_ffi.so ;;
esac

for language in "${languages[@]}"; do
  out="target/bindings/${language}"
  rm -rf "$out"
  cargo run --locked -q -p uniffi-bindgen -- generate "$lib" --language "$language" --out-dir "$out" --no-format
  echo "${language}: $(cd "$out" && find . -type f | sort | tr '\n' ' ')"
done
