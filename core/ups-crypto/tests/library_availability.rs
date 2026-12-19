//! DEV-10: which algorithms of profile UPS-MVP-1 (§4.1) the pinned aws-lc-rs provides through
//! its safe API, with the sizes FIPS 203/204, RFC 8032 and RFC 7748 require. KAT vectors per
//! primitive come with each primitive (TA-01); this only pins down availability.

#![allow(clippy::unwrap_used)]

use aws_lc_rs::signature::KeyPair;
use aws_lc_rs::{aead, agreement, digest, hkdf, kem, rand, signature};

#[test]
fn sha256_and_sha3_256() {
    assert_eq!(digest::digest(&digest::SHA256, b"abc").as_ref().len(), 32);
    // SHA3-256 is the X-Wing combiner hash.
    assert_eq!(digest::digest(&digest::SHA3_256, b"abc").as_ref().len(), 32);
}

#[test]
fn hkdf_sha256_and_aes_256_gcm() {
    let prk = hkdf::Salt::new(hkdf::HKDF_SHA256, b"salt").extract(b"ikm");
    let mut key = [0u8; 32];
    prk.expand(&[b"info"], hkdf::HKDF_SHA256)
        .unwrap()
        .fill(&mut key)
        .unwrap();
    let key = aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_256_GCM, &key).unwrap());
    let mut data = b"record".to_vec();
    let nonce = || aead::Nonce::assume_unique_for_key([3; 12]);
    key.seal_in_place_append_tag(nonce(), aead::Aad::from(b"aad"), &mut data)
        .unwrap();
    assert_eq!(data.len(), 6 + 16);
    let plain = key
        .open_in_place(nonce(), aead::Aad::from(b"aad"), &mut data)
        .unwrap();
    assert_eq!(plain, b"record");
}

#[test]
fn ed25519_from_seed() {
    let pair = signature::Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
    let sig = pair.sign(b"msg");
    assert_eq!(sig.as_ref().len(), 64);
    signature::UnparsedPublicKey::new(&signature::ED25519, pair.public_key().as_ref())
        .verify(b"msg", sig.as_ref())
        .unwrap();
}

#[test]
fn ecdsa_p256_sha256_verification() {
    let rng = rand::SystemRandom::new();
    let pair =
        signature::EcdsaKeyPair::generate(&signature::ECDSA_P256_SHA256_FIXED_SIGNING).unwrap();
    let sig = pair.sign(&rng, b"msg").unwrap();
    // Uncompressed X9.63 point, as CryptoKit exports it.
    assert_eq!(pair.public_key().as_ref().len(), 65);
    signature::UnparsedPublicKey::new(
        &signature::ECDSA_P256_SHA256_FIXED,
        pair.public_key().as_ref(),
    )
    .verify(b"msg", sig.as_ref())
    .unwrap();
}

#[test]
fn x25519_from_private_bytes() {
    let a = agreement::PrivateKey::from_private_key(&agreement::X25519, &[9; 32]).unwrap();
    let b = agreement::PrivateKey::from_private_key(&agreement::X25519, &[5; 32]).unwrap();
    let b_pub = b.compute_public_key().unwrap();
    assert_eq!(b_pub.as_ref().len(), 32);
    let peer = agreement::UnparsedPublicKey::new(&agreement::X25519, b_pub.as_ref());
    let shared =
        agreement::agree(&a, peer, aws_lc_rs::error::Unspecified, |s| Ok(s.to_vec())).unwrap();
    assert_eq!(shared.len(), 32);
}

#[test]
fn ml_kem_768_random_keys_only() {
    let dk = kem::DecapsulationKey::generate(&kem::ML_KEM_768).unwrap();
    let ek = dk.encapsulation_key().unwrap();
    assert_eq!(ek.key_bytes().unwrap().as_ref().len(), 1184);
    assert_eq!(dk.key_bytes().unwrap().as_ref().len(), 2400);
    let (ct, ss) = ek.encapsulate().unwrap();
    assert_eq!(ct.as_ref().len(), 1088);
    let ss2 = dk.decapsulate(ct.as_ref().into()).unwrap();
    assert_eq!(ss.as_ref(), ss2.as_ref());
    // Gap (DEV-10): no safe API derives a key pair from the 64-byte seed (d, z), which X-Wing
    // and the deterministic K-BACKUP need.
}

#[test]
fn ml_dsa_65_from_seed() {
    let alg = &signature::ML_DSA_65_SIGNING;
    let pair = signature::PqdsaKeyPair::from_seed(alg, &[1; 32]).unwrap();
    assert_eq!(pair.public_key().as_ref().len(), 1952);
    let again = signature::PqdsaKeyPair::from_seed(alg, &[1; 32]).unwrap();
    assert_eq!(pair.public_key().as_ref(), again.public_key().as_ref());
    let mut sig = vec![0u8; alg.signature_len()];
    let n = pair.sign(b"msg", &mut sig).unwrap();
    assert_eq!(n, 3309);
    signature::UnparsedPublicKey::new(&signature::ML_DSA_65, pair.public_key().as_ref())
        .verify(b"msg", &sig[..n])
        .unwrap();
}
