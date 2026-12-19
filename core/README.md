# core

Rust workspace with all security logic of UPS (spec §2). The core performs no I/O on its own:
hardware keys, the token, network, storage and integrity signals are reached only through ports
implemented by the platform.

| Crate | Responsibility | Depends on |
|---|---|---|
| `ups-ports` | Platform ports for I/O: `BlobStore`, `HttpPort`, `RelayPort`, `Clock`, `PortError` (DEV-01) | – |
| `ups-crypto` | Crypto profile UPS-MVP-1; the only caller of the crypto library | – |
| `ups-audit` | Hash-chained event log | crypto |
| `ups-keys` | Key model, key registry, `KeyProviderA` / `KeyProviderB` ports | crypto, audit |
| `ups-vault` | Record vault, levels D and H | crypto, keys |
| `ups-dbar` | Signals, alarm state machine, actions | keys, audit |
| `ups-policy` | Operation classes and required factors (pure functions) | dbar |
| `ups-credentials` | SD-JWT VC, OpenID4VCI, OpenID4VP, status list | crypto, keys, vault, policy |
| `ups-access` | Passkeys (WebAuthn), account rebinding | keys, vault, policy |
| `ups-recovery` | 2-of-3 Shamir, recovery kit, backup package | crypto, keys, vault |
| `ups-ffi` | UniFFI facade, the only API visible to platforms | all |
| `ups-testkit` | Software doubles of the ports for tests; dev-dependency only | ports, crypto, keys, dbar |

Every crate except `ups-crypto` may also depend on `ups-ports`. Barrier ports live in
`ups-keys::ports`, the `SignalSource` port in `ups-dbar`. Decisions: `spec/decisions.md`.

```bash
cargo test --workspace --locked
../scripts/gen-bindings.sh   # Swift and Kotlin bindings into target/bindings/
../scripts/check-ffi.sh      # calls the facade through the C ABI from Python
```

`tools/uniffi-bindgen` is the binding generator, pinned to the UniFFI version of `ups-ffi`.
