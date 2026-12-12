//! XChaCha20-Poly1305 (draft-irtf-cfrg-xchacha-03, section 2.3) over the
//! RustCrypto crate: the one cipher of the blob and the key file (contract
//! section 1).

use chacha20poly1305::aead::AeadInOut;
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::error::VaultError;
use crate::key::Key;

/// The nonce's length in bytes.
pub const NONCE_LEN: usize = 24;

/// The tag's length in bytes.
pub const TAG_LEN: usize = 16;

fn cipher(key: &Key) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new(key.as_bytes().into())
}

/// The ciphertext and its 16-byte tag. `bad-layout` past the cipher's
/// limit on a plaintext's length.
pub fn seal(
    key: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, VaultError> {
    let mut buf = plain.to_vec();
    cipher(key)
        .encrypt_in_place(&XNonce::from(*nonce), aad, &mut buf)
        .map_err(|_| VaultError::BadLayout)?;
    Ok(buf)
}

/// The plaintext of `seal`'s output, cleared when dropped, or
/// `open-failed`.
pub fn open(
    key: &Key,
    nonce: &[u8; NONCE_LEN],
    aad: &[u8],
    sealed: &[u8],
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let mut buf = Zeroizing::new(sealed.to_vec());
    cipher(key)
        .decrypt_in_place(&XNonce::from(*nonce), aad, &mut *buf)
        .map_err(|_| VaultError::OpenFailed)?;
    Ok(buf)
}
