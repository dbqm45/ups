use zeroize::Zeroizing;

/// Secret byte string that is zeroed when dropped (spec §4.4 rule 5).
///
/// Used for every software secret in the core: S-A, S-B, derived vault keys, ECDH and ML-KEM
/// shared secrets returned by the Secure Enclave port, recovery shares. It deliberately
/// implements neither `Debug`, `Display`, `Clone` nor any serialization trait, so a secret
/// cannot end up in a log line, an error message or a persisted structure by accident, and every
/// copy is explicit.
///
/// ```compile_fail
/// # use ups_crypto::SecretBytes;
/// let s = SecretBytes::new(vec![1, 2, 3]);
/// println!("{:?}", s); // SecretBytes is not Debug
/// ```
///
/// ```compile_fail
/// # use ups_crypto::SecretBytes;
/// let s = SecretBytes::new(vec![1, 2, 3]);
/// let _ = format!("{}", s); // SecretBytes is not Display
/// ```
///
/// ```compile_fail
/// # use ups_crypto::SecretBytes;
/// let s = SecretBytes::new(vec![1, 2, 3]);
/// let _copy = s.clone(); // SecretBytes is not Clone
/// ```
pub struct SecretBytes(Zeroizing<Vec<u8>>);

impl SecretBytes {
    /// Takes ownership of `bytes`; they are zeroed when the value is dropped.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Copies `bytes` into a new secret. The caller remains responsible for zeroing the source.
    pub fn copy_from_slice(bytes: &[u8]) -> Self {
        Self::new(bytes.to_vec())
    }

    /// Read access to the secret bytes. Keep the borrow short and never log the result.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    /// Write access, for filling a secret buffer in place (e.g. from the crypto library).
    pub(crate) fn expose_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }

    /// Length in bytes.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the secret is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Constant-time comparison with another secret of the same length.
    ///
    /// Returns `false` for different lengths (the length itself is not secret in UPS: all
    /// secrets have fixed, public sizes).
    pub fn ct_eq(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        let diff = self
            .expose()
            .iter()
            .zip(other.expose())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b));
        std::hint::black_box(diff) == 0
    }
}

impl From<Vec<u8>> for SecretBytes {
    fn from(bytes: Vec<u8>) -> Self {
        Self::new(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_the_wrapped_bytes() {
        let s = SecretBytes::new(vec![7; 32]);
        assert_eq!(s.len(), 32);
        assert!(!s.is_empty());
        assert_eq!(s.expose(), &[7; 32]);
    }

    #[test]
    fn ct_eq_compares_content_and_length() {
        let a = SecretBytes::copy_from_slice(&[1, 2, 3]);
        assert!(a.ct_eq(&SecretBytes::copy_from_slice(&[1, 2, 3])));
        assert!(!a.ct_eq(&SecretBytes::copy_from_slice(&[1, 2, 4])));
        assert!(!a.ct_eq(&SecretBytes::copy_from_slice(&[1, 2])));
    }
}
