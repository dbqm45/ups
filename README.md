# UPS

Privacy-preserving identity wallet for iPhone: one SD-JWT VC credential, passwordless sign-in
with passkeys, a FIDO2 token as a second independent barrier, deterministic alarms and
rotation (DBAR) and 2-of-3 recovery. All security logic lives in a Rust core shared with the
later Android app.

> **Status: MVP in development.** UPS works only with the test services in `services/`. It must
> not be used with real identity documents or payments before an independent audit.

## Repository

| Path | Contents |
|---|---|
| [`core/`](core/) | Rust workspace: crypto profile, keys, vault, audit log, policy, DBAR, credentials, passkeys, recovery, UniFFI facade |
| [`ios/`](ios/) | iOS app (SwiftUI), passkey provider extension and platform adapters |
| [`android/`](android/) | Core build and adapter skeletons for Android (no UI in the MVP) |
| [`services/`](services/) | Test services: demo issuer, verifier, relying party, alarm relay |
| [`token-sim/`](token-sim/) | Software CTAP2 authenticator for CI |
| [`spec/`](spec/) | Profile, decisions, test vectors, threat model |
| [`tests/`](tests/) | End-to-end tests and attack simulations |
| [`docs/plan.md`](docs/plan.md) | Work plan (checklist, in Polish) |

## Development

```bash
scripts/check-core.sh          # fmt, clippy -D warnings, tests of the Rust core
scripts/check-supply-chain.sh  # cargo-deny and cargo-vet (needs both installed)
scripts/check-ffi.sh           # generate bindings and call the facade through the C ABI
scripts/check-ffi-probe.sh     # DEV-09 prototype: core ports implemented in Python/Swift via UniFFI
scripts/build-android.sh       # build ups-ffi for Android with cargo-ndk (needs an Android NDK)
scripts/check-reproducible.sh  # build ups-ffi twice from different paths and compare the libraries
scripts/coverage.sh            # branch coverage of ups-crypto, ups-policy, ups-dbar (min 90%)
scripts/check-services.sh      # fmt, clippy, tests of the test services (see services/README.md)
scripts/check-token-sim.sh     # fmt, clippy, tests, cargo-deny of the CTAP simulator (token-sim/)
```

Contribution rules: [`CONTRIBUTING.md`](CONTRIBUTING.md). Releases are versioned automatically
from Conventional Commits; see [`CHANGELOG.md`](CHANGELOG.md).
