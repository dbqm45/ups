//! Software CTAP 2.1 authenticator replacing the FIDO2 token in CI (spec §7.4, §10.3).
//!
//! The simulator speaks the same protocol as a token over NFC: ISO 7816-4 APDUs carrying CTAP2
//! messages (`NFCCTAP_MSG`). Over a socket each APDU travels in a frame prefixed with its length
//! as a big-endian `u32`; one TCP connection corresponds to one tap of the token (one NFC
//! session), so the FIDO applet must be selected at the start of every connection.
//!
//! Implemented so far: applet selection and `authenticatorGetInfo` with configurable
//! capabilities ([`TokenConfig`]). `clientPIN`, `makeCredential`, `getAssertion` with
//! `hmac-secret` and fault injection follow in P4.

mod apdu;
mod authenticator;
mod config;
mod ctap;
mod net;

pub use apdu::{Apdu, ApduError, Response, StatusWord};
pub use authenticator::{Authenticator, FIDO_AID};
pub use config::{Profile, TokenConfig};
pub use ctap::{CtapCommand, CtapStatus};
pub use net::{Client, read_frame, serve, serve_connection, write_frame};
