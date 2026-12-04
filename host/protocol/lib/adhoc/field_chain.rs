// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Transforms applied to packet fields and chunked streams.
//!
//! The transmitter runs a chain from the field toward the wire; the receiver runs it in the
//! opposite direction. The connection selects stages by the chain identifier. Stage state is reused
//! across chunks and reset when a new stream starts.

use crate::lib::adhoc::connection::receiver::Rx;
use crate::lib::adhoc::connection::transmitter::Tx;
use alloc::boxed::Box;

/// What is done with the sink or the source of a stream of bytes when the stream ends: `true` - it
/// is whole, `false` - torn (the connection lost, the pack dropped). Armed right before the stream
/// starts (`Rx::on_stream_complete`, `Tx::on_stream_complete`), it runs instead of the default -
/// the sink flushed, the source dropped - once.
pub type StreamComplete = Box<dyn FnOnce(bool) + Send>;

/// A stage of a chain with its design-time parameters (leaf-first order in a chain).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// A run of built-in stages - `[Zstd(level)]`, `[ChaCha20]`, `[Envelope]` - one after another:
    /// the native library runs them in one call a window ( [`crate::lib::stages`] ). `[Zstd]` - one
    /// zstd frame per stream; `[ChaCha20]` on a pack or a field - the newest key of the session, 12
    /// bytes in clear ahead of each pack (the id of the key and the sequence), so that every pack
    /// decrypts alone; `[Envelope]` - the pack sealed for one reader and signed by its author.
    Stages(NativeStage),
    /// Application-defined transform stage. The connection constructs its sending and receiving
    /// implementations and supplies the configured stage arguments.
    Custom(CustomStage),
}

/// One run of built-in stages, leaf first - a compressor, then a cipher -: their kinds and levels. Zstd's level is its level, an
/// Envelope's is its flags: 1 - sealed, 2 - signed; 0 for ChaCha20. No second stage - `kind2` 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub kind1: i32,
    pub level1: i32,
    pub kind2: i32,
    pub level2: i32,
}

/// A run of built-in stages as a stage of a chain ( `stages::run` ): its kinds and levels, and how its two sides are made. The
/// native library runs it: a host with no such stage has none of its code.
#[derive(Clone, Copy, Debug)]
pub struct NativeStage {
    pub run: Run,
    pub tx: fn(Run) -> Box<dyn CustomTx>,
    pub rx: fn(Run) -> Box<dyn CustomRx>,
}

impl PartialEq for NativeStage {
    fn eq(&self, other: &Self) -> bool {
        self.run == other.run
    }
}

impl Eq for NativeStage {}

/// The keys of the stream a run of stages carries, when they are not those of the connection it goes on: the chain of a tunnel. A
/// `ChaCha20` enciphers with the newest key of `keys` and deciphers with the key a stream names there; an `Envelope` seals and opens
/// with `envelope`. Nothing of the connection is looked at then: no key here - the stream is refused, it is not ciphered with another.
#[derive(Clone)]
pub struct Keys {
    pub keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>,
    pub envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>,
}

impl Keys {
    /// `keys` - a ring ( `keyring::Keyring` ).
    pub fn new(keys: alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>, envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>) -> Self {
        Self { keys: Some(keys), envelope }
    }

    /// No key and no Envelope: nothing is made.
    pub fn none() -> Self {
        Self { keys: None, envelope: None }
    }
}

impl Default for Keys {
    fn default() -> Self {
        Self::none()
    }
}

/// The two sides of a custom stage with the parameters of its use: made once per level of nesting,
/// armed again for every stream.
#[derive(Clone, Copy, Debug)]
pub struct CustomStage {
    pub name: &'static str,
    /// The parameters, in the order the attribute of the stage declares them.
    pub args: &'static [Arg],
    pub tx: fn(&'static [Arg]) -> Box<dyn CustomTx>,
    pub rx: fn(&'static [Arg]) -> Box<dyn CustomRx>,
}

/// A parameter of a custom stage as the description gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg {
    Int(i64),
    Float(f64),
    Str(&'static str),
    /// An array of integers ( any integer type, bool, char ) valued in the description.
    Ints(&'static [i64]),
    /// An array of float / double valued in the description.
    Floats(&'static [f64]),
    /// An array of strings valued in the description.
    Strs(&'static [&'static str]),
    /// Not valued in the description (a key, a nonce): the code of the stage gives it at run time.
    Runtime,
}

impl PartialEq for CustomStage {
    /// One stage, one use: the stages of a chain are compared to reuse what is made.
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.args == other.args
    }
}

impl Eq for CustomStage {}

/// The sending side of a custom stage.
pub trait CustomTx: Send {
    /// A new stream begins.
    fn rearm(&mut self) {}
    /// The keys of the stream, in place of the connection's: a tunnel's ( [`Keys`] ). Until it is armed again.
    fn keys(&mut self, _keys: &Keys) {}
    /// The window `dst` with the bytes of the stream, this stage applied: `inner` fills a window
    /// with the bytes of the stages nearer the leaf. `true` - the stream is out. Passing `dst` to
    /// `inner` as it is - the stage changes nothing.
    fn get_bytes(&mut self, dst: &mut Tx<'_>, inner: &mut dyn FnMut(&mut Tx<'_>) -> bool) -> bool;
}

/// The receiving side of a custom stage.
pub trait CustomRx: Send {
    /// A new stream begins.
    fn rearm(&mut self) {}
    /// The keys of the stream, in place of the connection's: a tunnel's ( [`Keys`] ). Until it is armed again.
    fn keys(&mut self, _keys: &Keys) {}
    /// The bytes of the window `src`, this stage undone, to `inner` - the stages nearer the leaf. A
    /// window with nothing in it asks to flush what the stage holds.
    fn put_bytes(&mut self, src: &mut Rx<'_>, inner: &mut dyn FnMut(&mut Rx<'_>));
}

/// The stages of a connection that has no chains.
pub fn no_stages(_chain: u32) -> &'static [Stage] {
    &[]
}

// stream packs
