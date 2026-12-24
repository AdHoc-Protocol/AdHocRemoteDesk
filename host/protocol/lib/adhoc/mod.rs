// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Incremental protocol encoding, decoding, and connection state.
//!
//! * [`connection`] contains receivers, transmitters, resumable sessions, tunnels, and keyrings.
//! * [`BytesSrc`] and [`BytesDst`] connect protocol state machines to transports.
//! * [`chain`] composes transforms for packet fields and chunked streams.
//! * [`ascii`] and [`varint_text`] encode and decode text on the wire.
//! * [`crc32c`], [`date_time`], [`uuid`], [`decimal`], [`bit_fields`] and [`bits_kernel`] are the functions of field types and
//!   checks, each in a file of its own; [`utils`] holds the cell of a connection, [`helpers`] what only the code of a user takes.
//! * [`handlers`], [`spin_lock`], and [`dns`] provide event dispatch, synchronization, and TXT
//!   lookup.

pub mod ascii;
mod bytes;
pub mod buf;
pub mod sys;
pub use bytes::{BytesDst, BytesSrc, Spill};
#[path = "field_chain.rs"]
pub mod chain;
pub mod connection;
/// CRC-32C ( Castagnoli ): the check of a framed pack.
pub mod crc32c;
#[cfg(not(target_os = "none"))]
#[cfg(feature = "dns")]
pub mod dns;
pub mod handlers;
#[cfg(not(target_os = "none"))]
pub mod spin_lock;
pub mod utils;
pub mod varint_text;
