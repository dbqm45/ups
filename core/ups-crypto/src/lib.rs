//! Crypto profile UPS-MVP-1: the only crate allowed to call the crypto library.

#![deny(unsafe_code)]

mod secret;

pub use secret::SecretBytes;
