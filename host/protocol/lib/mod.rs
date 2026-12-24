// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Rust runtime for AdHoc protocol connections.
//!
//! [`adhoc`] provides incremental encoding, decoding, transform chains, and session management.
//! [`collections`] contains compact collections and reusable storage. [`network`] supplies TCP,
//! WebSocket, datagram, and in-process transports. [`chacha20`], [`noise`], [`x25519`] and
//! [`chain`] provide encryption and key agreement, [`stages`] the built-in stages of a chain (Zstd, ChaCha20, Envelope), in the
//! native library [`crypto`].
//!
//! On a target with no OS ( `target_os = "none"`: a microcontroller, no std ) only the core is built - [`adhoc`] and
//! [`collections`] with the platform of `adhoc::sys`; what takes sockets, files, threads or the native library is not.

pub mod adhoc;
#[cfg(not(target_os = "none"))]
pub mod chacha20;
#[cfg(not(target_os = "none"))]
#[path = "conn_chain.rs"]
pub mod chain;
pub mod collections;
#[cfg(not(target_os = "none"))]
pub mod crypto;
#[cfg(not(target_os = "none"))]
pub mod network;
#[cfg(not(target_os = "none"))]
pub mod noise;
#[cfg(not(target_os = "none"))]
pub mod x25519;
