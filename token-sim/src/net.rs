//! Socket transport: length-prefixed APDU frames over TCP, one connection per NFC session.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, PoisonError};

use crate::{Apdu, Authenticator, Response};

/// Largest accepted frame: an extended APDU with 65 535 data bytes plus header and `Le`.
const MAX_FRAME: usize = 65_535 + 9;

/// Writes one frame: big-endian `u32` length, then the bytes.
pub fn write_frame(stream: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let len = u32::try_from(bytes.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "frame too large"))?;
    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()
}

/// Reads one frame; `Ok(None)` when the peer closed the connection between frames.
pub fn read_frame(stream: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 4];
    match stream.read_exact(&mut len) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let len = usize::try_from(u32::from_be_bytes(len)).unwrap_or(usize::MAX);
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "frame too large",
        ));
    }
    let mut bytes = vec![0u8; len];
    stream.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

/// Serves one connection (one NFC session) until the peer closes it.
pub fn serve_connection(
    token: &Mutex<Authenticator>,
    stream: &mut (impl Read + Write),
) -> io::Result<()> {
    token
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .begin_session();
    while let Some(apdu) = read_frame(stream)? {
        let response = token
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .handle_apdu(&apdu);
        write_frame(stream, &response)?;
    }
    Ok(())
}

/// Accepts connections forever, one at a time, like a single physical token.
pub fn serve(listener: TcpListener, token: Arc<Mutex<Authenticator>>) -> io::Result<()> {
    for stream in listener.incoming() {
        let mut stream = stream?;
        if let Err(e) = serve_connection(&token, &mut stream) {
            eprintln!("token-sim: session ended with error: {e}");
        }
    }
    Ok(())
}

/// Minimal client, used by tests and by core test doubles to talk to a running simulator.
#[derive(Debug)]
pub struct Client {
    stream: TcpStream,
}

impl Client {
    /// Connects: starts a new NFC session.
    pub fn connect(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Ok(Self {
            stream: TcpStream::connect(addr)?,
        })
    }

    /// Sends a command APDU and returns the response APDU.
    pub fn transmit(&mut self, apdu: &Apdu) -> io::Result<Response> {
        write_frame(&mut self.stream, &apdu.encode())?;
        let bytes = read_frame(&mut self.stream)?.ok_or_else(|| {
            io::Error::new(io::ErrorKind::UnexpectedEof, "simulator closed the session")
        })?;
        Response::parse(&bytes)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "short response APDU"))
    }

    /// Selects the FIDO applet.
    pub fn select_fido(&mut self) -> io::Result<Response> {
        self.transmit(&Apdu {
            cla: 0x00,
            ins: 0xA4,
            p1: 0x04,
            p2: 0x00,
            data: crate::FIDO_AID.to_vec(),
            le: Some(256),
        })
    }

    /// Sends a CTAP2 message (`command || CBOR`) in an `NFCCTAP_MSG` APDU and returns
    /// `status || CBOR` from the response data.
    pub fn ctap(&mut self, message: &[u8]) -> io::Result<Vec<u8>> {
        let response = self.transmit(&Apdu {
            cla: 0x80,
            ins: 0x10,
            p1: 0x00,
            p2: 0x00,
            data: message.to_vec(),
            le: Some(65_536),
        })?;
        if response.is_ok() {
            Ok(response.data)
        } else {
            Err(io::Error::other(format!(
                "status word {:02X}{:02X}",
                response.sw[0], response.sw[1]
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_and_eof_between_frames_ends_cleanly() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"abc").unwrap();
        write_frame(&mut buf, b"").unwrap();
        let mut r = buf.as_slice();
        assert_eq!(read_frame(&mut r).unwrap(), Some(b"abc".to_vec()));
        assert_eq!(read_frame(&mut r).unwrap(), Some(Vec::new()));
        assert_eq!(read_frame(&mut r).unwrap(), None);
    }

    #[test]
    fn oversized_frames_are_refused() {
        let len = u32::try_from(MAX_FRAME + 1).unwrap().to_be_bytes();
        assert!(read_frame(&mut len.as_slice()).is_err());
    }
}
