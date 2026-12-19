//! ISO 7816-4 command and response APDUs, short and extended length.

/// A parsed command APDU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apdu {
    /// Class byte.
    pub cla: u8,
    /// Instruction byte.
    pub ins: u8,
    /// Parameter 1.
    pub p1: u8,
    /// Parameter 2.
    pub p2: u8,
    /// Command data (empty when `Lc` is absent).
    pub data: Vec<u8>,
    /// Expected response length (`Le`); `None` when absent. 0 in `Le` means the maximum.
    pub le: Option<usize>,
}

/// Why a byte string is not a valid command APDU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApduError {
    /// Fewer than the four header bytes.
    TooShort,
    /// Lc/Le encoding does not match the length of the APDU.
    BadLength,
}

impl Apdu {
    /// Parses the four cases of ISO 7816-4 in short and extended form.
    pub fn parse(bytes: &[u8]) -> Result<Self, ApduError> {
        let (header, body) = bytes.split_at_checked(4).ok_or(ApduError::TooShort)?;
        let [cla, ins, p1, p2] = header.try_into().map_err(|_| ApduError::TooShort)?;
        let short_le = |b: u8| if b == 0 { 256 } else { usize::from(b) };
        let ext_le = |hi: u8, lo: u8| match usize::from(u16::from_be_bytes([hi, lo])) {
            0 => 65_536,
            n => n,
        };
        let (data, le) = match *body {
            // Case 1: header only.
            [] => (Vec::new(), None),
            // Case 2 short: Le.
            [le] => (Vec::new(), Some(short_le(le))),
            // Case 2 extended: 00 Le1 Le2.
            [0, hi, lo] => (Vec::new(), Some(ext_le(hi, lo))),
            // Extended Lc: 00 Lc1 Lc2 data [Le1 Le2].
            [0, hi, lo, ref rest @ ..] if !rest.is_empty() => {
                let lc = usize::from(u16::from_be_bytes([hi, lo]));
                match rest.len().checked_sub(lc) {
                    Some(0) => (rest.to_vec(), None),
                    Some(2) => {
                        let (data, le) = rest.split_at(lc);
                        (data.to_vec(), Some(ext_le(le[0], le[1])))
                    }
                    _ => return Err(ApduError::BadLength),
                }
            }
            // Short Lc: Lc data [Le].
            [lc, ref rest @ ..] => {
                let lc = usize::from(lc);
                if lc == 0 {
                    return Err(ApduError::BadLength);
                }
                match rest.len().checked_sub(lc) {
                    Some(0) => (rest.to_vec(), None),
                    Some(1) => (rest[..lc].to_vec(), Some(short_le(rest[lc]))),
                    _ => return Err(ApduError::BadLength),
                }
            }
        };
        Ok(Self {
            cla,
            ins,
            p1,
            p2,
            data,
            le,
        })
    }

    /// Encodes the APDU; uses the extended form when data or `Le` exceed the short limits.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![self.cla, self.ins, self.p1, self.p2];
        let extended = self.data.len() > 255 || self.le.is_some_and(|le| le > 256);
        let len16 = |n: usize| u16::try_from(n % 65_536).unwrap_or(0).to_be_bytes();
        if extended {
            out.push(0);
            if !self.data.is_empty() {
                out.extend(len16(self.data.len()));
                out.extend(&self.data);
            }
            if let Some(le) = self.le {
                out.extend(len16(le));
            }
        } else {
            if !self.data.is_empty() {
                out.push(u8::try_from(self.data.len()).unwrap_or(0));
                out.extend(&self.data);
            }
            if let Some(le) = self.le {
                out.push(u8::try_from(le % 256).unwrap_or(0));
            }
        }
        out
    }
}

/// ISO 7816-4 status words used by the FIDO NFC applet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusWord {
    /// `9000`: success.
    Ok,
    /// `6700`: wrong length.
    WrongLength,
    /// `6985`: conditions of use not satisfied (applet not selected).
    ConditionsNotSatisfied,
    /// `6A82`: file or application not found.
    NotFound,
    /// `6D00`: instruction not supported.
    InsNotSupported,
    /// `6E00`: class not supported.
    ClaNotSupported,
}

impl StatusWord {
    /// The two status bytes.
    pub const fn bytes(self) -> [u8; 2] {
        match self {
            Self::Ok => [0x90, 0x00],
            Self::WrongLength => [0x67, 0x00],
            Self::ConditionsNotSatisfied => [0x69, 0x85],
            Self::NotFound => [0x6A, 0x82],
            Self::InsNotSupported => [0x6D, 0x00],
            Self::ClaNotSupported => [0x6E, 0x00],
        }
    }
}

/// A response APDU: data followed by a status word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Response data.
    pub data: Vec<u8>,
    /// Status bytes `SW1 SW2`.
    pub sw: [u8; 2],
}

impl Response {
    /// A response with data and status.
    pub fn new(data: Vec<u8>, sw: StatusWord) -> Self {
        Self {
            data,
            sw: sw.bytes(),
        }
    }

    /// Encodes as `data || SW1 SW2`.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        out.extend(self.sw);
        out
    }

    /// Splits `data || SW1 SW2`; `None` if shorter than two bytes.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let split = bytes.len().checked_sub(2)?;
        let (data, sw) = bytes.split_at(split);
        Some(Self {
            data: data.to_vec(),
            sw: [sw[0], sw[1]],
        })
    }

    /// Whether the status is `9000`.
    pub fn is_ok(&self) -> bool {
        self.sw == StatusWord::Ok.bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apdu(data: usize, le: Option<usize>) -> Apdu {
        Apdu {
            cla: 0x80,
            ins: 0x10,
            p1: 0,
            p2: 0,
            data: vec![0xAB; data],
            le,
        }
    }

    #[test]
    fn round_trips_all_cases_in_short_and_extended_form() {
        for (data, le) in [
            (0, None),
            (0, Some(256)),
            (0, Some(65_536)),
            (5, None),
            (5, Some(256)),
            (255, Some(1)),
            (256, None),
            (1_000, Some(65_536)),
            (3, Some(1_000)),
        ] {
            let a = apdu(data, le);
            assert_eq!(Apdu::parse(&a.encode()), Ok(a), "data {data}, le {le:?}");
        }
    }

    #[test]
    fn parses_the_fido_select_command() {
        let select = [
            0x00, 0xA4, 0x04, 0x00, 0x08, 0xA0, 0x00, 0x00, 0x06, 0x47, 0x2F, 0x00, 0x01, 0x00,
        ];
        let a = Apdu::parse(&select).unwrap();
        assert_eq!((a.cla, a.ins, a.p1), (0x00, 0xA4, 0x04));
        assert_eq!(a.data, [0xA0, 0x00, 0x00, 0x06, 0x47, 0x2F, 0x00, 0x01]);
        assert_eq!(a.le, Some(256));
    }

    #[test]
    fn rejects_inconsistent_lengths() {
        assert_eq!(Apdu::parse(&[0, 0, 0]), Err(ApduError::TooShort));
        assert_eq!(
            Apdu::parse(&[0x80, 0x10, 0, 0, 5, 1, 2]),
            Err(ApduError::BadLength)
        );
        assert_eq!(
            Apdu::parse(&[0x80, 0x10, 0, 0, 0, 0, 9, 1]),
            Err(ApduError::BadLength)
        );
    }

    #[test]
    fn response_splits_status_word() {
        let r = Response::parse(&[1, 2, 0x90, 0x00]).unwrap();
        assert_eq!(r.data, [1, 2]);
        assert!(r.is_ok());
        assert_eq!(Response::parse(&[0x90]), None);
    }
}
