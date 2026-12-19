#!/usr/bin/env bash
# DEV-02 prototype: builds core/tools/ffi-probe, generates its Python bindings and runs
# tests/foreign_ports.py, which implements the probe's foreign traits (sync, async, a session
# object) in Python and drives them through the core-side adapters over the C ABI.
set -euo pipefail
cd "$(dirname "$0")/../core"
cargo build --locked -p ffi-probe
case "$(uname -s)" in
  Darwin) lib=target/debug/libffi_probe.dylib ;;
  *) lib=target/debug/libffi_probe.so ;;
esac
out=target/bindings/ffi-probe
rm -rf "$out"
for language in python swift kotlin; do
  cargo run --locked -q -p uniffi-bindgen -- generate "$lib" --language "$language" \
    --out-dir "$out/$language" --no-format
done
cp "$lib" "$out/python/"
python3 -I -c "import sys; sys.path.insert(0, '$out/python'); exec(open('tools/ffi-probe/tests/foreign_ports.py').read())"

# The same checks from Swift, when a Swift toolchain is available (CI on Linux has one).
if command -v swiftc >/dev/null; then
  swift="$out/swift"
  swiftc -module-name probe_check -I "$swift" -Xcc -fmodule-map-file="$swift/ffi_probeFFI.modulemap" \
    "$swift/ffi_probe.swift" tools/ffi-probe/tests/main.swift \
    -L target/debug -lffi_probe -o "$out/probe-swift"
  LD_LIBRARY_PATH=target/debug DYLD_LIBRARY_PATH=target/debug "$out/probe-swift"
else
  echo "swiftc not found: skipping the Swift checks"
fi
