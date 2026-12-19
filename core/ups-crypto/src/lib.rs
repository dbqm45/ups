//! Crypto profile UPS-MVP-1: the only crate allowed to call the crypto library.

#![deny(unsafe_code)]

mod aws_lc_ext;
mod secret;

pub use secret::SecretBytes;
