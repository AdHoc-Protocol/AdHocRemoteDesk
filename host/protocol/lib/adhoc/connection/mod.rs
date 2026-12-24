// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Protocol connections and the state shared by their transport sessions.
//!
//! Receivers and transmitters perform incremental serialization. External connections expose
//! transport controls; keyrings, groups, control packets, and tunnels manage session behavior.

#[cfg(not(target_os = "none"))]
pub mod control;
pub mod event;
pub mod external;
pub mod levels;
pub mod receiver;
pub mod transmitter;

/// The keys of a session as the core holds them: the slot of a receiver, of a transmitter, of a transport
/// ( `RxState::keys`, `TxState::keys` ), empty until the session takes keys. Filled by the code of the keys
/// ( `keyring::Keyring` ) - the core names none of it: a host with no `[ChaCha20]` pack and no tunnel has none of it.
///
/// # Safety
///
/// Only `keyring::Keyring` is one: the stages read the keys of a slot as a ring with no check.
pub unsafe trait Secrets: core::any::Any + Send + Sync {
    /// The session is over: its keys go.
    fn clear(&self);
    /// The keys of `older` - of the socket the session had before it moved here ( a reclaim, a reconnect ) - go ahead of
    /// these: a pack still in flight under one of them is read.
    fn adopt(&self, older: &dyn Secrets);
}

/// Packet encryption key: a 32-byte ChaCha20 key, 12-byte base nonce, and an identifier carried
/// unencrypted in the packet header. What a handshake gives ( `noise::NoiseNK::pack_key` ) and a ring
/// holds ( `keyring::Keyring` ): here, so that what makes a key takes no ring.
#[derive(Clone)]
pub struct Key {
    pub id: u32,
    pub key: [u8; 32],
    pub iv: [u8; 12],
}

impl Key {
    pub fn new(id: u32, key: [u8; 32], iv: [u8; 12]) -> Self {
        Self { id, key, iv }
    }
}

impl core::fmt::Debug for Key {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Key").field("id", &self.id).finish_non_exhaustive()
    }
}
