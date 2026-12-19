# token-sim

Software CTAP 2.1 authenticator used instead of a real FIDO2 token in CI (spec §7.4). Implements
`getInfo`, `clientPIN`, `makeCredential`, `getAssertion` with `hmac-secret` over a local socket
and can inject faults: rolled-back counter, bad signature, another key, broken session.
