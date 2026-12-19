//! The simulated FIDO NFC applet: applet selection and CTAP2 dispatch.

use crate::ctap::{self, CtapCommand, CtapStatus};
use crate::{Apdu, Response, StatusWord, TokenConfig};

/// Application identifier of the FIDO applet (FIDO NFC protocol).
pub const FIDO_AID: [u8; 8] = [0xA0, 0x00, 0x00, 0x06, 0x47, 0x2F, 0x00, 0x01];

/// Answer to a successful applet selection: the U2F/FIDO version string.
const SELECT_RESPONSE: &[u8] = b"FIDO_2_0";

const INS_SELECT: u8 = 0xA4;
const INS_NFCCTAP_MSG: u8 = 0x10;

/// One simulated token. Keeps credentials and counters across sessions (added in P4); the
/// applet selection is per session.
#[derive(Debug, Clone)]
pub struct Authenticator {
    config: TokenConfig,
    selected: bool,
}

impl Authenticator {
    /// A token with the given capabilities.
    pub fn new(config: TokenConfig) -> Self {
        Self {
            config,
            selected: false,
        }
    }

    /// Capabilities of this token.
    pub fn config(&self) -> &TokenConfig {
        &self.config
    }

    /// Starts a new NFC session: the applet must be selected again.
    pub fn begin_session(&mut self) {
        self.selected = false;
    }

    /// Processes one encoded command APDU and returns the encoded response APDU.
    pub fn handle_apdu(&mut self, bytes: &[u8]) -> Vec<u8> {
        let response = match Apdu::parse(bytes) {
            Ok(apdu) => self.handle(&apdu),
            Err(_) => Response::new(Vec::new(), StatusWord::WrongLength),
        };
        response.encode()
    }

    fn handle(&mut self, apdu: &Apdu) -> Response {
        match (apdu.cla, apdu.ins) {
            (0x00, INS_SELECT) if apdu.p1 == 0x04 => {
                if apdu.data == FIDO_AID {
                    self.selected = true;
                    Response::new(SELECT_RESPONSE.to_vec(), StatusWord::Ok)
                } else {
                    self.selected = false;
                    Response::new(Vec::new(), StatusWord::NotFound)
                }
            }
            (0x80, INS_NFCCTAP_MSG) => {
                if !self.selected {
                    return Response::new(Vec::new(), StatusWord::ConditionsNotSatisfied);
                }
                Response::new(self.handle_ctap(&apdu.data), StatusWord::Ok)
            }
            (0x00 | 0x80, _) => Response::new(Vec::new(), StatusWord::InsNotSupported),
            _ => Response::new(Vec::new(), StatusWord::ClaNotSupported),
        }
    }

    /// Processes one CTAP2 message (`command byte || CBOR parameters`) and returns
    /// `status byte || CBOR response`.
    pub fn handle_ctap(&mut self, message: &[u8]) -> Vec<u8> {
        let Some((&command, params)) = message.split_first() else {
            return vec![CtapStatus::InvalidLength.byte()];
        };
        match CtapCommand::from_byte(command) {
            Some(CtapCommand::GetInfo) if params.is_empty() => {
                let mut out = vec![CtapStatus::Ok.byte()];
                out.extend(ctap::encode_get_info(&self.config));
                out
            }
            Some(CtapCommand::GetInfo) => vec![CtapStatus::InvalidLength.byte()],
            _ => vec![CtapStatus::InvalidCommand.byte()],
        }
    }
}

impl Default for Authenticator {
    fn default() -> Self {
        Self::new(TokenConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn select() -> Vec<u8> {
        Apdu {
            cla: 0x00,
            ins: INS_SELECT,
            p1: 0x04,
            p2: 0x00,
            data: FIDO_AID.to_vec(),
            le: Some(256),
        }
        .encode()
    }

    fn ctap_msg(message: &[u8]) -> Vec<u8> {
        Apdu {
            cla: 0x80,
            ins: INS_NFCCTAP_MSG,
            p1: 0,
            p2: 0,
            data: message.to_vec(),
            le: Some(65_536),
        }
        .encode()
    }

    #[test]
    fn select_answers_with_the_fido_version() {
        let mut token = Authenticator::default();
        let r = Response::parse(&token.handle_apdu(&select())).unwrap();
        assert!(r.is_ok());
        assert_eq!(r.data, b"FIDO_2_0");
    }

    #[test]
    fn ctap_messages_need_a_selected_applet_in_every_session() {
        let mut token = Authenticator::default();
        let get_info = ctap_msg(&[CtapCommand::GetInfo.byte()]);
        let r = Response::parse(&token.handle_apdu(&get_info)).unwrap();
        assert_eq!(r.sw, StatusWord::ConditionsNotSatisfied.bytes());

        token.handle_apdu(&select());
        let r = Response::parse(&token.handle_apdu(&get_info)).unwrap();
        assert!(r.is_ok());
        assert_eq!(r.data[0], CtapStatus::Ok.byte());

        token.begin_session();
        let r = Response::parse(&token.handle_apdu(&get_info)).unwrap();
        assert_eq!(r.sw, StatusWord::ConditionsNotSatisfied.bytes());
    }

    #[test]
    fn unknown_or_unimplemented_commands_are_rejected() {
        let mut token = Authenticator::default();
        assert_eq!(token.handle_ctap(&[]), [CtapStatus::InvalidLength.byte()]);
        assert_eq!(
            token.handle_ctap(&[0x7F]),
            [CtapStatus::InvalidCommand.byte()]
        );
        assert_eq!(
            token.handle_ctap(&[CtapCommand::MakeCredential.byte(), 0xA0]),
            [CtapStatus::InvalidCommand.byte()]
        );
        let r = Response::parse(&token.handle_apdu(&[0x00, 0xB0, 0, 0])).unwrap();
        assert_eq!(r.sw, StatusWord::InsNotSupported.bytes());
        let r = Response::parse(&token.handle_apdu(&[0x00, 0xA4, 0x04, 0x00, 1, 0xFF])).unwrap();
        assert_eq!(r.sw, StatusWord::NotFound.bytes());
    }
}
