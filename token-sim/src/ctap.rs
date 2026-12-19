//! CTAP2 command bytes, status codes and the `authenticatorGetInfo` encoding.

use ciborium::Value;

use crate::TokenConfig;

/// CTAP2 command bytes (CTAP 2.1 §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtapCommand {
    /// `authenticatorMakeCredential` (0x01).
    MakeCredential,
    /// `authenticatorGetAssertion` (0x02).
    GetAssertion,
    /// `authenticatorGetInfo` (0x04).
    GetInfo,
    /// `authenticatorClientPIN` (0x06).
    ClientPin,
    /// `authenticatorReset` (0x07).
    Reset,
    /// `authenticatorGetNextAssertion` (0x08).
    GetNextAssertion,
    /// `authenticatorSelection` (0x0B).
    Selection,
}

impl CtapCommand {
    /// Command byte.
    pub const fn byte(self) -> u8 {
        match self {
            Self::MakeCredential => 0x01,
            Self::GetAssertion => 0x02,
            Self::GetInfo => 0x04,
            Self::ClientPin => 0x06,
            Self::Reset => 0x07,
            Self::GetNextAssertion => 0x08,
            Self::Selection => 0x0B,
        }
    }

    /// Command for a byte, if it is one of the known commands.
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x01 => Some(Self::MakeCredential),
            0x02 => Some(Self::GetAssertion),
            0x04 => Some(Self::GetInfo),
            0x06 => Some(Self::ClientPin),
            0x07 => Some(Self::Reset),
            0x08 => Some(Self::GetNextAssertion),
            0x0B => Some(Self::Selection),
            _ => None,
        }
    }
}

/// CTAP2 status codes used by the simulator (CTAP 2.1 §8.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtapStatus {
    /// `CTAP2_OK` (0x00).
    Ok,
    /// `CTAP1_ERR_INVALID_COMMAND` (0x01).
    InvalidCommand,
    /// `CTAP1_ERR_INVALID_LENGTH` (0x03).
    InvalidLength,
    /// `CTAP2_ERR_INVALID_CBOR` (0x12).
    InvalidCbor,
}

impl CtapStatus {
    /// Status byte.
    pub const fn byte(self) -> u8 {
        match self {
            Self::Ok => 0x00,
            Self::InvalidCommand => 0x01,
            Self::InvalidLength => 0x03,
            Self::InvalidCbor => 0x12,
        }
    }
}

/// Encodes the `authenticatorGetInfo` response map with integer keys in ascending order and
/// option keys in CTAP2 canonical order (shorter keys first, then bytewise).
pub fn encode_get_info(config: &TokenConfig) -> Vec<u8> {
    let text_array =
        |items: &[String]| Value::Array(items.iter().map(|s| Value::Text(s.clone())).collect());

    let mut options: Vec<(String, bool)> = vec![
        ("rk".into(), false),
        ("up".into(), true),
        ("plat".into(), false),
    ];
    if let Some(pin_set) = config.client_pin {
        options.push(("clientPin".into(), pin_set));
        options.push(("pinUvAuthToken".into(), true));
    }
    options.sort_by(|(a, _), (b, _)| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));

    let map = Value::Map(vec![
        (Value::Integer(0x01.into()), text_array(&config.versions)),
        (Value::Integer(0x02.into()), text_array(&config.extensions)),
        (
            Value::Integer(0x03.into()),
            Value::Bytes(config.aaguid.to_vec()),
        ),
        (
            Value::Integer(0x04.into()),
            Value::Map(
                options
                    .into_iter()
                    .map(|(k, v)| (Value::Text(k), Value::Bool(v)))
                    .collect(),
            ),
        ),
        (
            Value::Integer(0x05.into()),
            Value::Integer(config.max_msg_size.into()),
        ),
        (
            Value::Integer(0x06.into()),
            Value::Array(
                config
                    .pin_uv_auth_protocols
                    .iter()
                    .map(|p| Value::Integer((*p).into()))
                    .collect(),
            ),
        ),
    ]);
    let mut out = Vec::new();
    // Writing CBOR into a Vec cannot fail.
    let _ = ciborium::into_writer(&map, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Profile;

    fn decode(bytes: &[u8]) -> Vec<(Value, Value)> {
        match ciborium::from_reader(bytes).unwrap() {
            Value::Map(m) => m,
            other => panic!("not a map: {other:?}"),
        }
    }

    fn get(map: &[(Value, Value)], key: u8) -> &Value {
        &map.iter()
            .find(|(k, _)| *k == Value::Integer(key.into()))
            .unwrap()
            .1
    }

    #[test]
    fn get_info_of_the_reference_token_meets_spec_requirements() {
        let map = decode(&encode_get_info(&TokenConfig::default()));
        let keys: Vec<_> = map.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(
            keys,
            (1u8..=6)
                .map(|k| Value::Integer(k.into()))
                .collect::<Vec<_>>()
        );
        assert!(
            get(&map, 0x01)
                .as_array()
                .unwrap()
                .contains(&Value::Text("FIDO_2_1".into()))
        );
        assert!(
            get(&map, 0x02)
                .as_array()
                .unwrap()
                .contains(&Value::Text("hmac-secret".into()))
        );
        assert_eq!(
            get(&map, 0x03),
            &Value::Bytes(crate::config::SIM_AAGUID.to_vec())
        );
        let options = get(&map, 0x04).as_map().unwrap();
        assert!(options.contains(&(Value::Text("clientPin".into()), Value::Bool(true))));
        let option_keys: Vec<String> = options
            .iter()
            .map(|(k, _)| k.as_text().unwrap().to_owned())
            .collect();
        assert_eq!(
            option_keys,
            ["rk", "up", "plat", "clientPin", "pinUvAuthToken"]
        );
        assert_eq!(
            get(&map, 0x06),
            &Value::Array(vec![Value::Integer(2.into()), Value::Integer(1.into())])
        );
    }

    #[test]
    fn profiles_remove_the_pin_or_hmac_secret() {
        let no_pin = decode(&encode_get_info(&TokenConfig::for_profile(Profile::NoPin)));
        assert!(
            get(&no_pin, 0x04)
                .as_map()
                .unwrap()
                .contains(&(Value::Text("clientPin".into()), Value::Bool(false)))
        );
        let no_hmac = decode(&encode_get_info(&TokenConfig::for_profile(
            Profile::NoHmacSecret,
        )));
        assert!(
            !get(&no_hmac, 0x02)
                .as_array()
                .unwrap()
                .contains(&Value::Text("hmac-secret".into()))
        );
    }

    #[test]
    fn command_bytes_round_trip() {
        for b in 0u8..=0x0F {
            if let Some(c) = CtapCommand::from_byte(b) {
                assert_eq!(c.byte(), b);
            }
        }
    }
}
