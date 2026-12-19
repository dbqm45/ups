# ios

iOS app and platform adapters (spec §2.1, §2.3). Requires macOS, Xcode and iOS 26.

| Directory | Contents | Core port |
|---|---|---|
| `App/` | SwiftUI screens: Welcome, Wallet, Consent, Sign-in, Security, Token, Recovery, Activity | – |
| `CredentialProviderExt/` | Passkey provider extension (`ASCredentialProviderViewController`) | calls `ups-access` |
| `PlatformSecureEnclave/` | Barrier A: Secure Enclave, Keychain, LocalAuthentication | `KeyProviderA` |
| `PlatformToken/` | Barrier B: CTAP 2.1 over Core NFC | `KeyProviderB` |
| `PlatformIntegrity/` | App Attest and environment signals | `SignalSource` |
| `Transport/` | URLSession, alarm relay client, notifications | `HttpPort`, `RelayPort` |
| `Storage/` | Atomic writes in the App Group container | `BlobStore` |

Not created yet; see the P0 "Projekt iOS" section of `docs/plan.md`.
