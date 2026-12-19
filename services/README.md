# services

Test services only (spec §2.5). None of them keeps user accounts or an identifier shared
between services.

| Service | Role |
|---|---|
| `demo-issuer/` | Issues the "Demo PID" SD-JWT VC over OpenID4VCI, publishes the status list |
| `demo-verifier/` | Checks `age_over_18` over OpenID4VP |
| `demo-rp/` | Passkey sign-in and account rebinding after recovery |
| `alarm-relay/` | Forwards sealed alarms and heartbeats to the companion device |
