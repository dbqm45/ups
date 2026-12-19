//! Checks that the barrier ports can be implemented with plain `async fn` and driven from generic
//! core code, and that the futures they return are `Send` (the core may run on any thread).

use std::future::Future;

use ups_crypto::SecretBytes;
use ups_keys::ports::{
    AuthContext, KeyAccess, KeyAlgorithm, KeyHandle, KeyInfo, KeyProviderA, KeyProviderB, KeySpec,
    PinEntry, PromptInfo, TokenAssertion, TokenCredential, TokenInfo, TokenSession,
};
use ups_ports::{PortError, PortResult};
use ups_testkit::block_on;

struct FakeEnclave;

impl KeyProviderA for FakeEnclave {
    async fn begin_auth(&self, _reason: PromptInfo) -> PortResult<AuthContext> {
        Ok(AuthContext(1))
    }
    async fn generate(&self, spec: KeySpec) -> PortResult<KeyHandle> {
        Ok(KeyHandle(spec.label))
    }
    fn public_key(&self, _key: &KeyHandle) -> PortResult<Vec<u8>> {
        Ok(vec![4; 65])
    }
    async fn sign(
        &self,
        _key: &KeyHandle,
        data: &[u8],
        _auth: Option<&AuthContext>,
    ) -> PortResult<Vec<u8>> {
        Ok(data.to_vec())
    }
    async fn agree(
        &self,
        _key: &KeyHandle,
        _peer: &[u8],
        _auth: &AuthContext,
    ) -> PortResult<SecretBytes> {
        Ok(SecretBytes::new(vec![0; 32]))
    }
    async fn decapsulate(
        &self,
        _key: &KeyHandle,
        _ct: &[u8],
        _auth: &AuthContext,
    ) -> PortResult<SecretBytes> {
        Err(PortError::KeyMissing)
    }
    async fn attest(&self, client_data_hash: [u8; 32]) -> PortResult<Vec<u8>> {
        Ok(client_data_hash.to_vec())
    }
    fn info(&self, _key: &KeyHandle) -> PortResult<KeyInfo> {
        Ok(KeyInfo {
            exists: true,
            algorithm: KeyAlgorithm::P256Signing,
            requires_user_presence: true,
        })
    }
    fn delete(&self, _key: &KeyHandle) -> PortResult<()> {
        Ok(())
    }
}

struct FakeToken {
    retries: u8,
}

struct FakeSession {
    retries: u8,
}

impl TokenSession for FakeSession {
    async fn info(&mut self) -> PortResult<TokenInfo> {
        Ok(TokenInfo {
            aaguid: [0; 16],
            versions: vec!["FIDO_2_1".into()],
            extensions: vec!["hmac-secret".into(), "credProtect".into()],
            client_pin_set: true,
            pin_uv_auth_protocols: vec![2],
        })
    }
    async fn enroll(&mut self, _rp_id: &str, _pin: &PinEntry) -> PortResult<TokenCredential> {
        Ok(TokenCredential {
            credential_id: vec![1],
            public_key_cose: vec![],
            aaguid: [0; 16],
        })
    }
    async fn assert(
        &mut self,
        _credential_id: &[u8],
        _client_data_hash: [u8; 32],
        hmac_salt: Option<[u8; 32]>,
        _pin: &PinEntry,
    ) -> PortResult<TokenAssertion> {
        Ok(TokenAssertion {
            authenticator_data: vec![],
            signature: vec![],
            sign_count: 1,
            hmac_output: hmac_salt.map(|s| SecretBytes::copy_from_slice(&s)),
        })
    }
    async fn pin_retries(&mut self) -> PortResult<u8> {
        Ok(self.retries)
    }
}

impl KeyProviderB for FakeToken {
    type Session = FakeSession;
    async fn open_session(&self, _alert: PromptInfo) -> PortResult<FakeSession> {
        Ok(FakeSession {
            retries: self.retries,
        })
    }
}

fn prompt() -> PromptInfo {
    PromptInfo {
        text_key: "prompt.test".into(),
        params: vec![],
    }
}

/// Generic core-style code: one NFC session for several token calls.
async fn check_token_and_read_secret<B: KeyProviderB>(
    token: &B,
    pin: &PinEntry,
) -> PortResult<(u8, SecretBytes)> {
    let mut session = token.open_session(prompt()).await?;
    let info = session.info().await?;
    assert!(info.extensions.iter().any(|e| e == "hmac-secret"));
    let assertion = session.assert(&[1], [0; 32], Some([9; 32]), pin).await?;
    let retries = session.pin_retries().await?;
    let secret = assertion.hmac_output.ok_or(PortError::TokenUnsupported)?;
    Ok((retries, secret))
}

/// Generic core-style code: one authentication context for several Secure Enclave calls.
async fn generate_and_sign<A: KeyProviderA>(enclave: &A) -> PortResult<Vec<u8>> {
    let auth = enclave.begin_auth(prompt()).await?;
    let key = enclave
        .generate(KeySpec {
            algorithm: KeyAlgorithm::P256Signing,
            access: KeyAccess::UserPresence,
            label: "a-sig".into(),
        })
        .await?;
    enclave.sign(&key, b"statement", Some(&auth)).await
}

fn assert_send<F: Future + Send>(f: F) -> F {
    f
}

#[test]
fn token_port_drives_one_session_for_several_calls() {
    let token = FakeToken { retries: 8 };
    let pin = PinEntry(7);
    let (retries, secret) =
        block_on(assert_send(check_token_and_read_secret(&token, &pin))).unwrap();
    assert_eq!(retries, 8);
    assert_eq!(secret.expose(), &[9; 32]);
}

#[test]
fn enclave_port_shares_one_auth_context_and_reports_errors() {
    let enclave = FakeEnclave;
    assert_eq!(
        block_on(assert_send(generate_and_sign(&enclave))).unwrap(),
        b"statement"
    );
    let auth = AuthContext(1);
    let err = block_on(enclave.decapsulate(&KeyHandle("a-wrap".into()), &[], &auth));
    assert!(matches!(err, Err(PortError::KeyMissing)));
}
