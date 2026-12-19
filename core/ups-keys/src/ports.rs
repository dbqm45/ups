//! Ports to the two hardware barriers (spec §7.3): the Secure Enclave (barrier A) and the FIDO2
//! token over NFC (barrier B).
//!
//! Hardware keys appear in the core only as [`KeyHandle`]s (spec §2.4 rule 2). Secrets cross the
//! port boundary only towards the core, as [`SecretBytes`] that are zeroed on drop.

use std::future::Future;

use ups_crypto::SecretBytes;
use ups_ports::PortResult;

/// Opaque reference to a hardware key held by the platform.
///
/// For the Secure Enclave the platform maps it to the Keychain item that stores the key's
/// `dataRepresentation`. The core never sees key material.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyHandle(pub String);

/// Algorithm and purpose of a Secure Enclave key (spec §3.1, §3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAlgorithm {
    /// ECDSA P-256 signing key: K-A-SIG, K-A-STATE, K-A-HB, K-PASSKEY, K-HOLDER.
    P256Signing,
    /// P-256 key agreement: classical half of K-A-WRAP.
    P256KeyAgreement,
    /// ML-KEM-768 decapsulation key: post-quantum half of K-A-WRAP.
    MlKem768,
    /// ML-DSA-65 signing key: K-A-PQ.
    MlDsa65,
}

/// Access control of a Secure Enclave key (spec §3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAccess {
    /// `.privateKeyUsage` + `.userPresence`, `WhenPasscodeSetThisDeviceOnly`: every use needs
    /// Face ID, Touch ID or the device passcode. Barrier A working keys, passkeys, holder keys.
    UserPresence,
    /// `.privateKeyUsage` only, `AfterFirstUnlockThisDeviceOnly`: usable in the background after
    /// the first unlock. K-A-STATE and K-A-HB.
    AfterFirstUnlock,
}

/// Parameters of a key to generate in the Secure Enclave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySpec {
    /// Algorithm and purpose.
    pub algorithm: KeyAlgorithm,
    /// Access control.
    pub access: KeyAccess,
    /// Stable label for the Keychain item, e.g. `a-sig`, `passkey/<rp hash>`. Not secret.
    pub label: String,
}

/// What the platform reports about an existing key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInfo {
    /// Whether the key still exists (it disappears, e.g., when the passcode is removed: SIG-A-03).
    pub exists: bool,
    /// Algorithm of the key.
    pub algorithm: KeyAlgorithm,
    /// Whether every use requires user presence.
    pub requires_user_presence: bool,
}

/// Text shown in the system authentication prompt, as a String Catalog key with parameters
/// (spec §2.6 rule 4); the platform renders it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptInfo {
    /// String Catalog key, e.g. `prompt.confirm_operation`.
    pub text_key: String,
    /// Values substituted into the localized text.
    pub params: Vec<String>,
}

/// One user authentication, shared by all keys used in one operation (one Face ID prompt per
/// operation, spec §3.4). Opaque to the core; the iOS adapter maps it to an `LAContext`.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct AuthContext(pub u64);

/// Barrier A port: Secure Enclave keys and App Attest (spec §7.3, `KeyProviderA`).
pub trait KeyProviderA: Send + Sync {
    /// Starts one user authentication; prompts Face ID, Touch ID or the passcode.
    fn begin_auth(
        &self,
        reason: PromptInfo,
    ) -> impl Future<Output = PortResult<AuthContext>> + Send;

    /// Generates a new, non-exportable key.
    fn generate(&self, spec: KeySpec) -> impl Future<Output = PortResult<KeyHandle>> + Send;

    /// Public key in its standard encoding (X9.63 for P-256, FIPS 203/204 for ML-KEM/ML-DSA).
    fn public_key(&self, key: &KeyHandle) -> PortResult<Vec<u8>>;

    /// Signs `data`. `auth` is `None` only for keys with [`KeyAccess::AfterFirstUnlock`].
    fn sign(
        &self,
        key: &KeyHandle,
        data: &[u8],
        auth: Option<&AuthContext>,
    ) -> impl Future<Output = PortResult<Vec<u8>>> + Send;

    /// ECDH with a P-256 key agreement key; returns the 32-byte shared secret.
    fn agree(
        &self,
        key: &KeyHandle,
        peer_public_key: &[u8],
        auth: &AuthContext,
    ) -> impl Future<Output = PortResult<SecretBytes>> + Send;

    /// ML-KEM-768 decapsulation; returns the 32-byte shared secret.
    fn decapsulate(
        &self,
        key: &KeyHandle,
        ciphertext: &[u8],
        auth: &AuthContext,
    ) -> impl Future<Output = PortResult<SecretBytes>> + Send;

    /// App Attest: an attestation on first use of the App Attest key, an assertion afterwards,
    /// over `client_data_hash`.
    fn attest(
        &self,
        client_data_hash: [u8; 32],
    ) -> impl Future<Output = PortResult<Vec<u8>>> + Send;

    /// Whether the key exists and how it is protected.
    fn info(&self, key: &KeyHandle) -> PortResult<KeyInfo>;

    /// Deletes the key.
    fn delete(&self, key: &KeyHandle) -> PortResult<()>;
}

/// Token PIN collected by the UI before the NFC session opens (spec §7.3).
///
/// The PIN goes straight from the UI to the token adapter: the core only passes this opaque
/// handle along and can never read the PIN.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct PinEntry(pub u64);

/// Capabilities reported by `authenticatorGetInfo` (spec §6.4 step 3, §7.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    /// Authenticator model identifier.
    pub aaguid: [u8; 16],
    /// Supported CTAP versions, e.g. `FIDO_2_1`.
    pub versions: Vec<String>,
    /// Supported extensions, e.g. `hmac-secret`, `credProtect`.
    pub extensions: Vec<String>,
    /// `options.clientPin == true`: a PIN is set.
    pub client_pin_set: bool,
    /// Supported PIN/UV auth protocols (UPS requires 2).
    pub pin_uv_auth_protocols: Vec<u8>,
}

/// Result of `authenticatorMakeCredential` (K-B-CRED).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenCredential {
    /// Credential ID chosen by the token.
    pub credential_id: Vec<u8>,
    /// COSE-encoded ES256 public key.
    pub public_key_cose: Vec<u8>,
    /// Authenticator model identifier.
    pub aaguid: [u8; 16],
}

/// Result of `authenticatorGetAssertion`.
pub struct TokenAssertion {
    /// Authenticator data covered by the signature.
    pub authenticator_data: Vec<u8>,
    /// ES256 signature over `authenticator_data || client_data_hash`.
    pub signature: Vec<u8>,
    /// Signature counter (input for SIG-B-02).
    pub sign_count: u32,
    /// `hmac-secret` output (S-B or the share-2 key) when a salt was sent.
    pub hmac_output: Option<SecretBytes>,
}

/// One open NFC session with the token (spec §6.4: all steps of one operation share a session).
///
/// Dropping the session ends it; the iOS adapter then invalidates the `NFCTagReaderSession`.
pub trait TokenSession: Send {
    /// `authenticatorGetInfo`.
    fn info(&mut self) -> impl Future<Output = PortResult<TokenInfo>> + Send;

    /// `authenticatorClientPIN` (permission `mc`) + `authenticatorMakeCredential` with ES256,
    /// `credProtect = 3` and `hmac-secret = true` (spec §3.4, §7.4).
    fn enroll(
        &mut self,
        rp_id: &str,
        pin: &PinEntry,
    ) -> impl Future<Output = PortResult<TokenCredential>> + Send;

    /// `authenticatorClientPIN` (permission `ga`) + `authenticatorGetAssertion` over
    /// `client_data_hash`, with `hmac-secret` when `hmac_salt` is given.
    fn assert(
        &mut self,
        credential_id: &[u8],
        client_data_hash: [u8; 32],
        hmac_salt: Option<[u8; 32]>,
        pin: &PinEntry,
    ) -> impl Future<Output = PortResult<TokenAssertion>> + Send;

    /// `authenticatorClientPIN` / `getPINRetries` (input for SIG-B-03).
    fn pin_retries(&mut self) -> impl Future<Output = PortResult<u8>> + Send;
}

/// Barrier B port: the FIDO2 token (spec §7.3, `KeyProviderB`).
///
/// The spec's Swift form is `withSession(body)`; in Rust the session is a value whose lifetime
/// bounds the NFC session, which expresses the same rule without async closures.
pub trait KeyProviderB: Send + Sync {
    /// Session type of this provider.
    type Session: TokenSession;

    /// Opens the system NFC sheet and waits for the token.
    fn open_session(
        &self,
        alert: PromptInfo,
    ) -> impl Future<Output = PortResult<Self::Session>> + Send;
}
