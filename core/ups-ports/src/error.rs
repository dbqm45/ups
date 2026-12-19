/// Failure reported by a platform port.
///
/// The variants correspond to the error codes of spec §7.6 that originate in the platform layer.
/// The facade maps them to `UpsError`; DBAR receives barrier and integrity failures as signals.
/// Messages never carry secrets (spec §2.4 rule 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// The user dismissed a system prompt (Face ID sheet, NFC sheet). `USER_CANCELLED`.
    UserCancelled,
    /// User authentication failed. `AUTH_FAILED`.
    AuthFailed,
    /// The device has no passcode, so barrier A keys cannot exist. `PASSCODE_NOT_SET`.
    PasscodeNotSet,
    /// A hardware key referenced by a handle does not exist (any more). `KEY_MISSING`.
    KeyMissing,
    /// App Attest could not produce an attestation or assertion. `ATTESTATION_FAILED`.
    AttestationFailed,
    /// The device cannot read NFC tags. `NFC_UNAVAILABLE`.
    NfcUnavailable,
    /// The system NFC session ended before the exchange finished. `NFC_SESSION_TIMEOUT`.
    NfcSessionTimeout,
    /// The token lacks a required capability (spec §6.4 step 3). `TOKEN_UNSUPPORTED`.
    TokenUnsupported,
    /// Wrong token PIN; `retries` attempts remain. `TOKEN_PIN_INVALID(retries)`.
    TokenPinInvalid {
        /// PIN attempts the token reports as remaining.
        retries: u8,
    },
    /// The token PIN is blocked. `TOKEN_PIN_BLOCKED`.
    TokenPinBlocked,
    /// The token returned a CTAP error not covered above.
    TokenProtocol {
        /// CTAP status byte returned by the token.
        status: u8,
    },
    /// Reading or writing persistent storage failed. `STORAGE`.
    Storage(String),
    /// A network request failed before a response arrived. `NETWORK`.
    Network(String),
    /// Any other platform failure. `INTERNAL`.
    Internal(String),
}

/// Result of a port call.
pub type PortResult<T> = Result<T, PortError>;

impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserCancelled => f.write_str("user cancelled"),
            Self::AuthFailed => f.write_str("user authentication failed"),
            Self::PasscodeNotSet => f.write_str("device passcode not set"),
            Self::KeyMissing => f.write_str("hardware key missing"),
            Self::AttestationFailed => f.write_str("app attestation failed"),
            Self::NfcUnavailable => f.write_str("NFC unavailable"),
            Self::NfcSessionTimeout => f.write_str("NFC session timed out"),
            Self::TokenUnsupported => f.write_str("token unsupported"),
            Self::TokenPinInvalid { retries } => write!(f, "token PIN invalid, {retries} left"),
            Self::TokenPinBlocked => f.write_str("token PIN blocked"),
            Self::TokenProtocol { status } => write!(f, "token CTAP error 0x{status:02x}"),
            Self::Storage(msg) => write!(f, "storage: {msg}"),
            Self::Network(msg) => write!(f, "network: {msg}"),
            Self::Internal(msg) => write!(f, "internal: {msg}"),
        }
    }
}

impl std::error::Error for PortError {}
