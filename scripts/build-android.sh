#!/usr/bin/env bash
# Builds the core facade (ups-ffi) as a shared library for Android with cargo-ndk and checks the
# architecture of each result. Output: android/jniLibs/<abi>/libups_ffi.so (not committed).
#
# Needs: cargo-ndk, an Android NDK (ANDROID_NDK_HOME), readelf, and the Rust targets
# aarch64-linux-android and x86_64-linux-android (the emulator ABI).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/android/jniLibs"
# API 28: first level with StrongBox Keymaster, which the Android adapter of barrier A needs.
platform=28

cd "$root/core"
rustup target add aarch64-linux-android x86_64-linux-android >/dev/null
cargo ndk --platform "$platform" -t arm64-v8a -t x86_64 -o "$out" \
  build --locked --release -p ups-ffi

check() {
  local lib="$out/$1/libups_ffi.so"
  local machine
  machine="$(readelf -h "$lib" | sed -n 's/^ *Machine: *//p')"
  case "$machine" in
    *"$2"*) echo "$1: $machine ($(du -h "$lib" | cut -f1))" ;;
    *) echo "$1: unexpected machine '$machine' in $lib" >&2; exit 1 ;;
  esac
}
check arm64-v8a AArch64
check x86_64 X86-64
