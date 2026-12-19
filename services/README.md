# services

Test services only (spec §2.5). None of them keeps user accounts or an identifier shared
between services. Separate Rust workspace (axum, rustls); decisions in `spec/decisions.md`
(DEV-06).

| Service | Role | Port |
|---|---|---|
| `demo-issuer/` | Issues the "Demo PID" SD-JWT VC over OpenID4VCI, publishes the status list | 8443 |
| `demo-verifier/` | Checks `age_over_18` over OpenID4VP | 8444 |
| `demo-rp/` | Passkey sign-in and account rebinding after recovery | 8445 |
| `alarm-relay/` | Forwards sealed alarms and heartbeats to the companion device | 8446 |
| `common/` | Shared setup: TLS 1.3 only, `GET /health`, configuration | – |

Every service serves HTTPS with TLS 1.3 only, using a certificate from a local test CA.
So far each service answers only `GET /health`.

## Run

```bash
scripts/gen-certs.sh          # local test CA + one certificate per service, into certs/
docker compose up --build -d
scripts/smoke-test.sh         # health over TLS 1.3 with the test CA; TLS 1.2 must be rejected
docker compose down
```

Behind a Docker Hub rate limit, build through a mirror:
`BASE_REGISTRY=mirror.gcr.io/library docker compose up --build -d`.

Without Docker, run a binary directly:

```bash
cargo build
UPS_LISTEN=127.0.0.1:8443 UPS_TLS_CERT=certs/demo-issuer.crt UPS_TLS_KEY=certs/demo-issuer.key \
  target/debug/demo-issuer
```

Checks: `../scripts/check-services.sh` (fmt, clippy, tests, cargo-deny).
