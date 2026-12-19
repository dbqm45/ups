# token-sim

Software CTAP 2.1 authenticator used instead of a real FIDO2 token in CI (spec §7.4, DEV-07).

It speaks what an NFC token speaks: ISO 7816-4 APDUs (SELECT of the FIDO AID, then NFCCTAP_MSG
carrying CTAP 2.1 CBOR). Each APDU travels over TCP in a frame prefixed with its length as a
big-endian `u32`. One TCP connection is one NFC session.

```bash
cargo run -- --listen 127.0.0.1:7341 --profile reference   # or no-pin, no-hmac-secret
```

Implemented so far: `authenticatorGetInfo` with configurable versions, extensions and options.
Planned in P4: `clientPIN`, `makeCredential`, `getAssertion` with `hmac-secret`, and fault
injection (rolled-back counter, bad signature, another key, broken session).

Checks: `scripts/check-token-sim.sh`.
