//! Two AWS-LC functions that `aws-lc-rs` does not expose through its safe API (DEV-10, variant
//! A): ML-KEM-768 key generation from the 64-byte seed `(d, z)` of FIPS 203 and SHAKE256.
//!
//! This is the only module of the core with hand-written `unsafe` code. Each block calls one
//! documented AWS-LC function of the `aws-lc-sys` version that `aws-lc-rs` itself links, with
//! buffers whose lengths are checked first; every allocated AWS-LC object is owned by a guard
//! that frees it on all paths. AWS-LC cleanses memory in `OPENSSL_free`, so its copy of the
//! decapsulation key is zeroed when the key object is freed. Remove the module once
//! `aws-lc-rs` offers both operations (DEV-10, variant C).

#![allow(unsafe_code)]

use std::ptr::null_mut;

use aws_lc_sys::{
    EVP_DigestFinalXOF, EVP_DigestInit_ex, EVP_DigestUpdate, EVP_MD_CTX, EVP_MD_CTX_free,
    EVP_MD_CTX_new, EVP_PKEY, EVP_PKEY_CTX, EVP_PKEY_CTX_free, EVP_PKEY_CTX_kem_set_params,
    EVP_PKEY_CTX_new_id, EVP_PKEY_KEM, EVP_PKEY_free, EVP_PKEY_get_raw_private_key,
    EVP_PKEY_get_raw_public_key, EVP_PKEY_keygen_init, EVP_shake256, NID_MLKEM768,
};

use crate::SecretBytes;

// `aws-lc-sys` builds this function into its library on every target but declares it only in
// its optional `all-bindings` set, which has no prebuilt bindings for iOS. The declaration
// copies `include/openssl/experimental/kem_deterministic_api.h` of AWS-LC; the symbol carries
// the version prefix of the pinned `aws-lc-sys =0.48.0`, so a version change fails at link time
// instead of calling a different function.
unsafe extern "C" {
    #[link_name = "aws_lc_0_48_0_EVP_PKEY_keygen_deterministic"]
    fn EVP_PKEY_keygen_deterministic(
        ctx: *mut EVP_PKEY_CTX,
        out_pkey: *mut *mut EVP_PKEY,
        seed: *const u8,
        seed_len: *mut usize,
    ) -> std::os::raw::c_int;
}

/// Length of the ML-KEM key generation seed `d || z` (FIPS 203, `KeyGen_internal`).
pub(crate) const ML_KEM_768_SEED_LEN: usize = 64;
/// Length of an ML-KEM-768 encapsulation key.
pub(crate) const ML_KEM_768_EK_LEN: usize = 1184;
/// Length of an ML-KEM-768 decapsulation key.
pub(crate) const ML_KEM_768_DK_LEN: usize = 2400;

/// AWS-LC reported a failure, or an input had the wrong length. Carries no detail on purpose:
/// the inputs are secrets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LibraryFailure;

/// SHAKE256 of `input`, filling all of `out` (FIPS 202).
#[cfg_attr(not(test), expect(dead_code, reason = "used by X-Wing (DEV-10)"))]
pub(crate) fn shake256(input: &[u8], out: &mut [u8]) -> Result<(), LibraryFailure> {
    let ctx = MdCtx::new()?;
    // SAFETY: `ctx.0` is a valid, exclusively owned context; `EVP_shake256` returns a pointer to
    // a static digest description; a null engine selects the default implementation.
    check(unsafe { EVP_DigestInit_ex(ctx.0, EVP_shake256(), null_mut()) })?;
    // SAFETY: `input` is valid for reads of `input.len()` bytes for the duration of the call.
    check(unsafe { EVP_DigestUpdate(ctx.0, input.as_ptr().cast(), input.len()) })?;
    // SAFETY: `out` is valid for writes of `out.len()` bytes; the context was initialized with
    // an XOF, for which any output length is allowed.
    check(unsafe { EVP_DigestFinalXOF(ctx.0, out.as_mut_ptr(), out.len()) })
}

/// ML-KEM-768 key pair from the seed `d || z` (FIPS 203 `KeyGen_internal`). Returns the
/// decapsulation key (secret) and the encapsulation key, both in their FIPS 203 encodings.
#[cfg_attr(not(test), expect(dead_code, reason = "used by X-Wing (DEV-10)"))]
pub(crate) fn ml_kem_768_keypair_from_seed(
    seed: &SecretBytes,
) -> Result<(SecretBytes, Vec<u8>), LibraryFailure> {
    if seed.len() != ML_KEM_768_SEED_LEN {
        return Err(LibraryFailure);
    }
    // SAFETY: creating a context has no preconditions; a null engine selects the default.
    let ctx = PkeyCtx(unsafe { EVP_PKEY_CTX_new_id(EVP_PKEY_KEM, null_mut()) });
    if ctx.0.is_null() {
        return Err(LibraryFailure);
    }
    // SAFETY: `ctx.0` is a valid, exclusively owned context.
    check(unsafe { EVP_PKEY_keygen_init(ctx.0) })?;
    // SAFETY: as above; `NID_MLKEM768` is a KEM identifier known to this AWS-LC version.
    check(unsafe { EVP_PKEY_CTX_kem_set_params(ctx.0, NID_MLKEM768) })?;

    let mut key = Pkey(null_mut());
    let mut seed_len = seed.len();
    // SAFETY: `ctx.0` is initialized for key generation with ML-KEM-768 parameters; `key.0` is
    // null, so AWS-LC allocates a new key and stores it there (owned by the guard from then on);
    // `seed` is valid for reads of `seed_len` bytes, which AWS-LC checks against 64.
    check(unsafe {
        EVP_PKEY_keygen_deterministic(ctx.0, &mut key.0, seed.expose().as_ptr(), &mut seed_len)
    })?;
    if key.0.is_null() {
        return Err(LibraryFailure);
    }

    let mut dk = SecretBytes::new(vec![0; ML_KEM_768_DK_LEN]);
    let mut dk_len = ML_KEM_768_DK_LEN;
    // SAFETY: `key.0` is a valid ML-KEM-768 key; the buffer holds `dk_len` writable bytes and
    // AWS-LC fails instead of writing more.
    check(unsafe {
        EVP_PKEY_get_raw_private_key(key.0, dk.expose_mut().as_mut_ptr(), &mut dk_len)
    })?;
    let mut ek = vec![0; ML_KEM_768_EK_LEN];
    let mut ek_len = ML_KEM_768_EK_LEN;
    // SAFETY: as above, for the public key.
    check(unsafe { EVP_PKEY_get_raw_public_key(key.0, ek.as_mut_ptr(), &mut ek_len) })?;
    if dk_len != ML_KEM_768_DK_LEN || ek_len != ML_KEM_768_EK_LEN {
        return Err(LibraryFailure);
    }
    Ok((dk, ek))
}

fn check(status: std::os::raw::c_int) -> Result<(), LibraryFailure> {
    if status == 1 {
        Ok(())
    } else {
        Err(LibraryFailure)
    }
}

/// Owns an `EVP_PKEY_CTX`.
struct PkeyCtx(*mut EVP_PKEY_CTX);

impl Drop for PkeyCtx {
    fn drop(&mut self) {
        // SAFETY: the pointer is null or a context this guard exclusively owns; freeing null is
        // a no-op.
        unsafe { EVP_PKEY_CTX_free(self.0) }
    }
}

/// Owns an `EVP_PKEY`.
struct Pkey(*mut EVP_PKEY);

impl Drop for Pkey {
    fn drop(&mut self) {
        // SAFETY: the pointer is null or a key this guard exclusively owns; freeing null is a
        // no-op. AWS-LC cleanses the key material when freeing it.
        unsafe { EVP_PKEY_free(self.0) }
    }
}

/// Owns an `EVP_MD_CTX`.
struct MdCtx(*mut EVP_MD_CTX);

impl MdCtx {
    fn new() -> Result<Self, LibraryFailure> {
        // SAFETY: allocating a digest context has no preconditions.
        let ctx = unsafe { EVP_MD_CTX_new() };
        if ctx.is_null() {
            Err(LibraryFailure)
        } else {
            Ok(Self(ctx))
        }
    }
}

impl Drop for MdCtx {
    fn drop(&mut self) {
        // SAFETY: the pointer is a context this guard exclusively owns.
        unsafe { EVP_MD_CTX_free(self.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn tests(json: &str) -> Vec<Value> {
        let v: Value = serde_json::from_str(json).unwrap();
        v["tests"].as_array().unwrap().clone()
    }

    #[test]
    fn ml_kem_768_keygen_matches_acvp() {
        let cases = tests(include_str!(
            "../../../spec/test-vectors/acvp/ml-kem-768-keygen.json"
        ));
        assert_eq!(cases.len(), 25);
        for case in cases {
            let mut seed = hex(case["d"].as_str().unwrap());
            seed.extend(hex(case["z"].as_str().unwrap()));
            let (dk, ek) = ml_kem_768_keypair_from_seed(&SecretBytes::new(seed)).unwrap();
            let id = &case["tcId"];
            assert_eq!(ek, hex(case["ek"].as_str().unwrap()), "ek, tcId {id}");
            assert!(
                dk.expose() == hex(case["dk"].as_str().unwrap()),
                "dk, tcId {id}"
            );
        }
    }

    #[test]
    fn ml_kem_768_from_seed_imports_into_aws_lc_rs() {
        use aws_lc_rs::kem::{DecapsulationKey, EncapsulationKey, ML_KEM_768};
        let (dk, ek) = ml_kem_768_keypair_from_seed(&SecretBytes::new(vec![7; 64])).unwrap();
        let ek = EncapsulationKey::new(&ML_KEM_768, &ek).unwrap();
        let dk = DecapsulationKey::new(&ML_KEM_768, dk.expose()).unwrap();
        let (ct, ss) = ek.encapsulate().unwrap();
        let ss2 = dk.decapsulate(ct.as_ref().into()).unwrap();
        assert_eq!(ss.as_ref(), ss2.as_ref());
    }

    #[test]
    fn ml_kem_768_rejects_wrong_seed_length() {
        for len in [0, 32, 63, 65] {
            assert_eq!(
                ml_kem_768_keypair_from_seed(&SecretBytes::new(vec![0; len])).err(),
                Some(LibraryFailure)
            );
        }
    }

    #[test]
    fn shake256_matches_acvp() {
        let cases = tests(include_str!(
            "../../../spec/test-vectors/acvp/shake-256.json"
        ));
        assert_eq!(cases.len(), 60);
        for case in cases {
            let expected = hex(case["md"].as_str().unwrap());
            let mut out = vec![0; expected.len()];
            shake256(&hex(case["msg"].as_str().unwrap()), &mut out).unwrap();
            assert_eq!(out, expected, "tcId {}", case["tcId"]);
        }
    }

    #[test]
    fn shake256_known_empty_input() {
        // FIPS 202 SHAKE256("") first 32 bytes.
        let mut out = [0u8; 32];
        shake256(b"", &mut out).unwrap();
        assert_eq!(
            out.to_vec(),
            hex("46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f")
        );
    }
}
