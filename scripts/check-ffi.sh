#!/usr/bin/env bash
# Builds ups-ffi, generates Swift, Kotlin and Python bindings, and calls the facade from Python
# through the compiled shared library (spec §7: the facade is the only platform API).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
"$root/scripts/gen-bindings.sh" swift kotlin python

bindings="$root/core/target/bindings"
for f in swift/ups.swift swift/upsFFI.h swift/upsFFI.modulemap kotlin/uniffi/ups/ups.kt python/ups.py; do
  [ -s "$bindings/$f" ] || { echo "missing generated binding: $f" >&2; exit 1; }
done

case "$(uname -s)" in
  Darwin) cp "$root/core/target/debug/libups_ffi.dylib" "$bindings/python/" ;;
  *) cp "$root/core/target/debug/libups_ffi.so" "$bindings/python/" ;;
esac
PYTHONPATH="$bindings/python" python3 -I -c "import sys; sys.path.insert(0, '$bindings/python'); exec(open('$root/core/ups-ffi/tests/python_smoke.py').read())"
