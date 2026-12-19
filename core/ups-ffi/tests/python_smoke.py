"""Calls the facade through the generated Python bindings and the compiled C ABI.

Python bindings are not shipped; they exist so CI on Linux can exercise the same exported
symbols and serialization that the Swift and Kotlin bindings use.
Run via scripts/check-ffi.sh.
"""
import sys

import ups

version = ups.api_version()
if version != 1:
    sys.exit(f"expected api_version 1, got {version}")
print(f"api_version() = {version} via the C ABI")
