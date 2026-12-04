// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! X25519 key generation and agreement in the native library (RFC 7748).
//!
//! Keys and shared secrets are 32-byte arrays. Scalar clamping is performed by the library.
//! [`agree`] rejects non-contributory shared secrets.

use crate::lib::crypto::api;

/// Key length in bytes (`X25519.KEY`).
pub const KEY: usize = 32;

/// Generates a random secret and its corresponding public key. Returns `(secret, public)`, each as
/// a 32-byte array.
pub fn keypair() -> ([u8; KEY], [u8; KEY]) {
    let (mut secret, mut public) = ([0u8; KEY], [0u8; KEY]);
    // SAFETY: the sizes the call takes
    unsafe { (api().x25519_keypair)(secret.as_mut_ptr(), public.as_mut_ptr()) };
    (secret, public)
}

/// The public key of `secret`: its product with the base point 9.
pub fn public_key(secret: &[u8; KEY]) -> [u8; KEY] {
    let mut public = [0u8; KEY];
    // SAFETY: the sizes the call takes
    unsafe { (api().x25519_public)(public.as_mut_ptr(), secret.as_ptr()) };
    public
}

/// Computes the raw shared secret for `secret` and the peer public key. Returns `None` for a
/// non-contributory result, including low-order peer keys.
pub fn agree(secret: &[u8; KEY], peer: &[u8; KEY]) -> Option<[u8; KEY]> {
    let mut shared = [0u8; KEY];
    // SAFETY: the sizes the call takes
    (unsafe { (api().x25519)(shared.as_mut_ptr(), secret.as_ptr(), peer.as_ptr()) } != 0).then_some(shared)
}

// Tests - RFC 7748 §5.2 vectors
