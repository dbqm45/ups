//! Capabilities the simulated token reports.

/// Ready-made token profiles for the pairing tests of spec §6.4 and TA-10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// Meets every requirement of spec §3.4: CTAP 2.1, `hmac-secret`, `credProtect`, PIN set,
    /// PIN/UV protocol 2.
    Reference,
    /// Like [`Profile::Reference`] but without a PIN (pairing must fail: `TOKEN_UNSUPPORTED`).
    NoPin,
    /// Like [`Profile::Reference`] but without `hmac-secret` (pairing must fail).
    NoHmacSecret,
}

impl Profile {
    /// Parses `reference`, `no-pin` or `no-hmac-secret`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "reference" => Some(Self::Reference),
            "no-pin" => Some(Self::NoPin),
            "no-hmac-secret" => Some(Self::NoHmacSecret),
            _ => None,
        }
    }
}

/// What `authenticatorGetInfo` reports (CTAP 2.1 §6.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenConfig {
    /// `versions` (0x01).
    pub versions: Vec<String>,
    /// `extensions` (0x02).
    pub extensions: Vec<String>,
    /// `aaguid` (0x03).
    pub aaguid: [u8; 16],
    /// `options.clientPin` (0x04): `Some(true)` PIN set, `Some(false)` supported but not set.
    pub client_pin: Option<bool>,
    /// `maxMsgSize` (0x05).
    pub max_msg_size: u32,
    /// `pinUvAuthProtocols` (0x06), in order of preference.
    pub pin_uv_auth_protocols: Vec<u8>,
}

/// AAGUID of the simulator; the bytes spell `UPS token-sim v1`.
pub const SIM_AAGUID: [u8; 16] = *b"UPS token-sim v1";

impl TokenConfig {
    /// Configuration for a profile.
    pub fn for_profile(profile: Profile) -> Self {
        let mut config = Self {
            versions: vec!["FIDO_2_0".into(), "FIDO_2_1".into()],
            extensions: vec!["credProtect".into(), "hmac-secret".into()],
            aaguid: SIM_AAGUID,
            client_pin: Some(true),
            max_msg_size: 2048,
            pin_uv_auth_protocols: vec![2, 1],
        };
        match profile {
            Profile::Reference => {}
            Profile::NoPin => config.client_pin = Some(false),
            Profile::NoHmacSecret => config.extensions.retain(|e| e != "hmac-secret"),
        }
        config
    }
}

impl Default for TokenConfig {
    fn default() -> Self {
        Self::for_profile(Profile::Reference)
    }
}
