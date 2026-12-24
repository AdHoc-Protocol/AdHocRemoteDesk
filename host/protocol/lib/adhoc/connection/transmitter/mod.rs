// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Incremental packet encoding into caller-provided output buffers.
//!
//! [`TxState`] retains pending numeric values, bit packing, and nested packet slots between calls.
//! [`Tx`] combines this state with the current buffer and dereferences to it. Packet
//! implementations write through [`BytesSrc::get_bytes`].
//!
//! [`TxState::read`] selects packets through [`TxHost`], completes pending output, and runs the
//! encoder until the buffer fills or no packet is available. Numeric encoding state can continue
//! across buffers. Strings resume when the packet re-enters [`Tx::put_string`]; the state stores a
//! position rather than a reference into the packet.

use alloc::{boxed::Box, string::String, vec, vec::Vec};
use core::ops::{Deref, DerefMut};

use crate::lib::adhoc::chain::{self, Stage};

/// The streams, chains and files of a send in flight, as the core sees them: made by the first of them ( `chunked::TxStreams` ),
/// so the core names none of their code. A send with no stream field, no chain and no file never has one.
pub(crate) trait Streams: Send {
    /// The pack is dropped: the sources of the streams and the file in flight go, the hooks of the streams hear they were torn.
    fn abandon(&mut self);
}

/// Reports a field length or dimension above its protocol limit.
///
/// # Panics
///
/// Always panics with the field name, actual length, and limit. Call only after detecting overflow;
/// silently truncating a field would change the decoded value.
#[cold]
#[inline(never)]
#[track_caller]
pub fn overflow(what: &str, len: u64, max: u64) -> ! {
    panic!("{what}: {len}, above the limit of the description {max}")
}

/// What the transmitter does with the next buffer (`mode`).
pub mod mode {
    pub const OK: u8 = 0;
    pub const RETRY: u8 = 1;
    pub const VAL4: u8 = 2;
    pub const VAL8: u8 = 3;
    pub const BITS_BYTES: u8 = 4;
    pub const VARINT: u8 = 5;
    pub const BITS: u8 = 6;
    /// A 16-byte value parked whole: the low half in `u8`, the high one in `u8_`.
    pub const VAL16: u8 = 7;
    /// As `BITS_BYTES`, the value of 16 bytes: the low half in `u8`, the high one in `u8_`.
    pub const BITS_BYTES16: u8 = 8;
}

/// Numeric types whose array representation can be copied directly on little-endian targets.
///
/// # Safety
///
/// Every bit pattern of `size_of::<Self>()` bytes must be a valid value. Values must contain no
/// uninitialized padding, and their memory bytes on little-endian targets must match their wire
/// encoding. The conversion methods must read and write exactly `size_of::<Self>()` bytes.
pub unsafe trait Le: Copy {
    fn to_le_bytes_into(self, dst: &mut [u8]);
    fn from_le_slice(src: &[u8]) -> Self;
}

macro_rules! le {
    ($($t:ty),*) => {$(
        unsafe impl Le for $t {
            #[inline(always)]
            fn to_le_bytes_into(self, dst: &mut [u8]) {
                dst.copy_from_slice(&self.to_le_bytes());
            }
            #[inline(always)]
            fn from_le_slice(src: &[u8]) -> Self {
                <$t>::from_le_bytes(src.try_into().unwrap())
            }
        }
    )*};
}
le!(i16, u16, i32, u32, i64, u64, f32, f64);

/// Incrementally encodes a packet into [`Tx`]. Returns `true` when complete or `false` when the
/// buffer fills; saved state continues in the next output buffer.
pub trait BytesSrc {
    fn get_bytes(&self, dst: &mut Tx<'_>) -> bool;
}

/// A pack in the heap: a field of a pack in a cycle (`A` in `B`, `B` in `A`) - Rust has no type of
/// infinite size.
impl<T: BytesSrc + ?Sized> BytesSrc for Box<T> {
    #[inline(always)]
    fn get_bytes(&self, dst: &mut Tx<'_>) -> bool {
        (**self).get_bytes(dst)
    }
}

/// What the application hears of the packs a transmitter sends: `P` - the packs of the connection.
/// Set on the generated transmitter (its `handler`); the transmitter's thread calls it.
///
/// The transmitter never frees a pack: a send hands it the pack of its owner, and only the owner knows what is to be of it once
/// it is sent. That is what [`Self::on_serialized`] and [`Self::on_unsent`] are for: the owner registers here what it does
/// with its packs - takes a pack back with `core::mem::take` and frees it, returns it into its arena, or keeps it. A pack
/// that lives on after the send ( an `Arc` the application still holds ) needs no handler: the slot only lets its share go.
pub trait EventsHandler<P: ?Sized>: Send + Sync {
    /// A pack starts: its id is not written yet. A [`BytesCopy`] set in `tx.bytes_copy` now gets
    /// every byte of it; [`TxState::abandon`] now drops it - not a byte of it goes, the next pack
    /// does.
    fn on_serializing(&self, _tx: &mut TxState, _pack: &P) {}
    /// The pack is out: what is to be of it now is the owner's - freed, back into an arena, kept ( taken out of `pack` ). What
    /// it leaves in `pack`, the slot of the queue lets go.
    fn on_serialized(&self, _tx: &mut TxState, _pack: &mut P) {}
    /// The pack never went ( the queue discarded, the connection closed, cut mid-pack, declined by the state of its actor ): as
    /// [`Self::on_serialized`], the owner takes it back.
    fn on_unsent(&self, _pack: &mut P) {}
}

/// The bytes of the pack being sent as the transmitter writes them: to log them, to count them, to
/// keep them. Set in `TxState::bytes_copy` for one pack ([`EventsHandler::on_serializing`]); taken
/// away when the pack is out or dropped.
pub trait BytesCopy: Send + Sync {
    /// The bytes of the pack this write wrote - more follow in the next one.
    fn pass(&self, bytes: &[u8]);
    /// The last bytes of the pack: it is whole.
    fn done(&self, bytes: &[u8]);
    /// The pack was dropped before it was whole: what was copied of it is void.
    fn fail(&self);
}

/// The generated transmitter of a connection: the packs to send.
pub trait TxHost {
    /// The slots of the send, values in its [`Transmitter`]: a level of nesting of the packs each - [`TxCores`] when none of
    /// them has a collection field, else [`TxWhole`]. Past them the send takes slots of its own.
    type TxSlots: crate::lib::adhoc::connection::levels::Lend<TxSlot> + Default + Send;
    /// Takes the next pack to send (`_OnSerializing`): false - nothing to send.
    fn on_serializing(&mut self) -> bool;
    /// Continues the pack being sent; its state is in the slots of `dst`.
    fn get_bytes(&mut self, dst: &mut Tx<'_>) -> bool;
    /// The pack is out (`_OnSerialized`).
    fn on_serialized(&mut self);
    /// The pack `on_serializing` took is guaranteed: its bytes go into the journal of the
    /// connection.
    fn guaranteed(&self) -> bool {
        false
    }
    /// The id of the pack `on_serializing` took: named in the report when that pack is not sent.
    /// Default: -1, not known.
    fn taken_id(&self) -> i32 {
        -1
    }
    /// The pack `on_serializing` took is a frame of a tunnel with a Noise of its own ( `[Noise]` of
    /// its description ): the Noise of the socket does not seal it again ([`TxState::clear`]).
    /// Default: no.
    #[inline(always)]
    fn clear(&mut self) -> bool {
        false
    }
    /// The application hears that the pack `on_serializing` took starts: its id is not written yet,
    /// a [`BytesCopy`] it sets in `tx` copies the pack whole.
    #[inline(always)]
    fn serializing(&mut self, _tx: &mut TxState) {}
    /// The application hears that the pack is out, after `on_serialized`; the pack goes after this.
    #[inline(always)]
    fn serialized(&mut self, _tx: &mut TxState) {}
    /// Where the speed the transmitter gives bytes at is kept, bytes a second ([`TxState::gave`]
    /// measures it once a read that gave bytes): a field of the generated connection, a word - an atomic of 64 bits is not on
    /// every target. Default: none, not measured.
    #[inline(always)]
    fn speed(&self) -> Option<&core::sync::atomic::AtomicIsize> {
        None
    }
    /// The keys of the Envelope stages of the connection, when it has any: a transmitter made with no socket ( the packs queued
    /// into the journal offline ) takes them here.
    #[inline(always)]
    fn envelope(&self) -> Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>> {
        None
    }
    /// The queue is empty ([`on_serializing`](Self::on_serializing) gave nothing): the bytes of
    /// `Pulse_` into `dst` when the line has been silent
    /// ([`External::take_pulse`](crate::lib::adhoc::connection::external::External::take_pulse)).
    /// Returns how many; 0 - nothing to say. Never journaled. Default: nothing.
    #[inline(always)]
    fn pulse(&mut self, _dst: &mut [u8]) -> usize {
        0
    }
    /// The stages of the chain `id` this host runs sending by this connection.
    fn chain(_id: u32) -> &'static [Stage]
    where
        Self: Sized,
    {
        &[]
    }
}

/// One level of the pack being sent: the root pack, or a pack nested in it.
#[derive(Debug, Default, Clone)]
#[repr(C)]
pub struct TxSlot {
    pub state: u32,
    pub fields_nulls: i32,
    pub index0: i32,
    pub index_max0: i32,
    pub index1: i32,
    pub index_max1: i32,
    pub index2: i32,
    pub index_max2: i32,
    pub index3: i32,
    pub index_max3: i32,
    /// The end of the group of 8 items whose nulls byte went out last: its items that are there go
    /// before the next group (`index_fix` of a collection with one null bit an item).
    pub index_fix0: i32,
    pub index_fix1: i32,
    pub index_fix2: i32,
    pub index_fix3: i32,
    /// The keys of a map whose values are null, kept between the info and the sending of those keys
    /// (`tmp`).
    pub tmp: i32,
    /// The entry of a map whose pass skips the entries of the other kind: with a value or with a
    /// null one.
    pub entry: i32,
    /// Where the pass of a set or a map of 1- and 2-byte keys is: a bitset has no `n`-th key at
    /// hand, the next one is a step.
    pub seq: crate::lib::collections::token::Seq,
}

// The head of the slot is SlotCore ( a core is read as the slot ), its alignment - that of Cores.
const _: () = {
    use crate::lib::adhoc::connection::levels::SlotCore;
    use core::mem::{align_of, offset_of};
    assert!(offset_of!(TxSlot, state) == offset_of!(SlotCore, state) && offset_of!(TxSlot, fields_nulls) == offset_of!(SlotCore, fields_nulls));
    assert!(offset_of!(TxSlot, index0) == offset_of!(SlotCore, index0) && offset_of!(TxSlot, index_max0) == offset_of!(SlotCore, index_max0));
    assert!(align_of::<TxSlot>() <= 8);
};

/// The slots of a send, values in its [`Transmitter`]: `N` whole slots ( a host with collection fields ), that may grow to `M` levels.
pub type TxWhole<const N: usize, const M: usize> = crate::lib::adhoc::connection::levels::Whole<TxSlot, N, M>;
/// The slots of a send, values in its [`Transmitter`]: `N` cores ( a host none of whose packs has a collection field ), that may grow
/// to `M` levels.
pub type TxCores<const N: usize, const M: usize> =
    crate::lib::adhoc::connection::levels::Cores<N, { core::mem::size_of::<TxSlot>() - core::mem::size_of::<crate::lib::adhoc::connection::levels::SlotCore>() }, M>;

impl TxSlot {
    #[inline(always)]
    pub fn index_max_0(&mut self, max: i32) -> i32 {
        self.index0 = 0;
        self.index_max0 = max;
        max
    }
    #[inline(always)]
    pub fn index_max_1(&mut self, max: i32) -> i32 {
        self.index1 = 0;
        self.index_max1 = max;
        max
    }
    #[inline(always)]
    pub fn index_max_2(&mut self, max: i32) -> i32 {
        self.index2 = 0;
        self.index_max2 = max;
        max
    }
    #[inline(always)]
    pub fn next_index0(&mut self) -> bool {
        self.index0 += 1;
        self.index0 < self.index_max0
    }
    #[inline(always)]
    pub fn next_index1(&mut self) -> bool {
        self.index1 += 1;
        self.index1 < self.index_max1
    }
    #[inline(always)]
    pub fn next_index2(&mut self) -> bool {
        self.index2 += 1;
        self.index2 < self.index_max2
    }
    #[inline(always)]
    pub fn next_index3(&mut self) -> bool {
        self.index3 += 1;
        self.index3 < self.index_max3
    }
    /// The next item of the group whose nulls byte went out (`next_index_fix`).
    #[inline(always)]
    pub fn next_index_fix0(&mut self) -> bool {
        self.index0 += 1;
        self.index0 < self.index_fix0
    }
    #[inline(always)]
    pub fn next_index_fix1(&mut self) -> bool {
        self.index1 += 1;
        self.index1 < self.index_fix1
    }
    #[inline(always)]
    pub fn next_index_fix2(&mut self) -> bool {
        self.index2 += 1;
        self.index2 < self.index_fix2
    }
    #[inline(always)]
    pub fn next_index_fix3(&mut self) -> bool {
        self.index3 += 1;
        self.index3 < self.index_fix3
    }
}

/// What a transmitter keeps from buffer to buffer.
pub struct TxState {
    pub mode: u8,
    /// A value parked past 4 and 8 bytes goes on here: the code that parked it sets it ( `park16`, `put_varint`, the transactions
    /// of bits ), [`Tx::resume`] calls it - a host with no field of a kind links none of its code. false - no room yet.
    pub(crate) resume_cut: fn(&mut Tx<'_>) -> bool,
    pub u4: u32,
    pub u8: u64,
    pub u8_: u64,
    pub bytes_left: i32,
    pub bits: u32,
    pub bit: i32,
    bits_byte: usize,
    bits_transaction_bytes: usize,
    bits8_at: usize,
    // a string the buffer cut: 0 none, 1 its length is going out, 2 its characters
    str_phase: u8,
    str_pos: usize,
    str_low: u16,
    str_partial: bool,
    /// The ASCII head of the string being sent, found when its units were counted: copied with no
    /// second look.
    str_ascii: usize,
    /// The slots of the levels ( `levels` ): of the [`Transmitter`], or the state's own.
    levels: crate::lib::adhoc::connection::levels::Levels<TxSlot>,
    level: usize,
    depth: usize,
    in_pack: bool,
    /// The stages of the chains of the connection by their numbers ([`TxHost::chain`]).
    stages: fn(u32) -> &'static [Stage],
    /// The streams of chains in flight, the file field the buffer cut and the hook armed for the next stream ( `chunked::TxStreams` ):
    /// made by the first of them.
    streams: Option<Box<dyn Streams>>,
    /// The pack being sent is guaranteed ([`TxHost::guaranteed`]): its bytes are for the journal.
    pub guaranteed: bool,
    /// The pack being sent has nothing to give now ([`Tx::hold`]): the transmitter is to be woken,
    /// not given more room.
    pub held: bool,
    /// The pack being sent is a frame of a tunnel with a Noise of its own ([`TxHost::clear`]): so
    /// are the bytes of the last read - a read gives bytes of one kind.
    pub clear: bool,
    /// The pack taken last is of the other kind than the bytes before it: it goes from the next
    /// read on, its kind with it.
    switch: bool,
    /// What the buffer of [`read_one`](Self::read_one) holds before it, of the packs before: -1
    /// nothing, 0 sealed bytes, 1 frames in the clear - a pack of the other kind waits.
    pub(crate) before: i8,
    /// The packs go into the journal only - the session is parked: one of no guarantee is not sent,
    /// the next `on_serializing` gives its place back.
    pub journal_only: bool,
    /// The keys of the session: the ChaCha20 stage of a pack chain takes the newest. None - a session with no keys: nothing is
    /// made for it.
    pub keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>,
    /// The keys of the Envelope stages of the connection ( [`crate::lib::chain::Envelope`] ): what the packs it sends are sealed and signed with.
    pub envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>,
    /// Gets the bytes of the pack being sent: set for one pack, in
    /// [`EventsHandler::on_serializing`]; taken away when the pack is out ([`BytesCopy::done`]) or
    /// dropped ([`BytesCopy::fail`]).
    pub bytes_copy: Option<alloc::sync::Arc<dyn BytesCopy>>,
    /// Optional supplier of further fragments for a string chain leaf.
    ///
    /// Each call receives the previous fragment buffer, cleared with capacity retained, and returns
    /// the next owned UTF-8 fragment or `None`. Fragments follow the field string without length
    /// prefixes or separators and decode as one string. The supplier is used only by string chain
    /// leaves and is dropped on completion or abandonment.
    pub strs: Option<Box<dyn FnMut(String) -> Option<String> + Send>>,
    /// The bytes given and the clock since the speed was measured last ([`TxHost::speed`]).
    speed_bytes: i64,
    speed_at: i64,
    /// The queue was empty: the next bytes start the measure.
    speed_dry: bool,
    /// The queue was found empty in the read [`gave`](Self::gave) follows: after it, the measure
    /// starts again.
    dried: bool,
}

/// A pack the copy follows dropped with the transmitter: the copy hears it. The streams in flight go after it, with `streams`:
/// their hooks hear they were torn.
impl Drop for TxState {
    fn drop(&mut self) {
        if let Some(c) = self.bytes_copy.take() {
            c.fail();
        }
    }
}

impl Default for TxState {
    fn default() -> Self {
        Self::new()
    }
}

/// The pack in flight, level by level: a line a level, indented by its depth, with the state of its
/// slot - `<` marks the level being sent; then the mode and the flags of the pack. Empty between
/// packs.
impl core::fmt::Debug for TxState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if !self.in_pack {
            return Ok(());
        }
        for i in 0..self.depth.min(self.levels.len()) {
            writeln!(f, "{:\t<i$}level {i}\t{}{}", "", self.levels.state(i), if i == self.level { " <" } else { "" })?;
        }
        write!(f, "mode {} bytes_left {}", self.mode, self.bytes_left)?;
        for (on, what) in [(self.guaranteed, " guaranteed"), (self.held, " held"), (self.journal_only, " journal_only")] {
            if on {
                f.write_str(what)?;
            }
        }
        Ok(())
    }
}

impl TxState {
    /// A state of its own: with no keys.
    pub fn new() -> Self {
        Self::keyed(None)
    }

    /// The code goes to `level`, to its slot.
    #[inline(always)]
    pub(crate) fn set_level(&mut self, level: usize) {
        self.level = level;
        self.levels.set(level);
    }

    /// A slot for level `l`: past the slots there - the state's own ones, up to the levels the host names; deeper - overflow.
    #[inline(always)]
    pub(crate) fn ensure(&mut self, l: usize) {
        if !self.levels.ensure(l, self.level) {
            overflow("the nesting of packs", l as u64 + 1, self.levels.max as u64)
        }
    }

    /// The slot of level `i`.
    #[inline(always)]
    pub(crate) fn slot_at(&mut self, i: usize) -> &mut crate::lib::adhoc::connection::levels::SlotCore {
        // SAFETY: i < the slots there ( ensure )
        unsafe { &mut *self.levels.at(i) }
    }

    /// A new pack: level 0, its slot.
    #[inline(always)]
    pub(crate) fn start(&mut self) {
        self.level = 0;
        self.levels.start();
        self.slot_at(0).state = 0;
    }

    /// The slots of the owner where it is now: each call of a [`Transmitter`] into the state begins with it.
    #[inline(always)]
    pub(crate) fn lend(&mut self, slots: crate::lib::adhoc::connection::levels::Lent<TxSlot>) {
        self.levels.lend(slots, self.level);
    }

    /// A state with the keys of the session ( [`TxState::keys`] ): a transmitter of a connection has them from the start - no
    /// keys made to be replaced.
    pub fn keyed(keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>) -> Self {
        Self::keyed_own(keys, true)
    }

    /// `own` - a slot of its own; else the slots of its owner ( a [`Transmitter`] lends them ).
    pub(crate) fn keyed_own(keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>, own: bool) -> Self {
        Self {
            mode: mode::OK,
            resume_cut: |_| true,
            u4: 0,
            u8: 0,
            u8_: 0,
            bytes_left: 0,
            bits: 0,
            bit: 0,
            bits_byte: 0,
            bits_transaction_bytes: 0,
            bits8_at: 0,
            str_phase: 0,
            str_pos: 0,
            str_low: 0,
            str_partial: false,
            str_ascii: 0,
            levels: crate::lib::adhoc::connection::levels::Levels::new(own),
            level: 0,
            depth: 1,
            in_pack: false,
            stages: chain::no_stages,
            streams: None,
            guaranteed: false,
            held: false,
            clear: false,
            switch: false,
            before: -1,
            journal_only: false,
            keys,
            envelope: None,
            bytes_copy: None,
            strs: None,
            speed_bytes: 0,
            speed_at: 0,
            speed_dry: true,
            dried: false,
        }
    }

    /// The speed the bytes are given at, into the field the host names ([`TxHost::speed`]): the
    /// bytes the transport took since the last measure, over the time since then - measured once 10
    /// ms at least went by. A wait for the transport or the peer is counted, the time the queue is
    /// empty is not. Not averaged: the speed now. The clock of the loop pass; `n` is
    /// what the read returns, returned.
    #[inline]
    pub fn gave(&mut self, n: isize, speed: Option<&core::sync::atomic::AtomicIsize>) -> isize {
        if let (true, Some(speed)) = (0 < n, speed) {
            let now = crate::lib::adhoc::sys::now_nanos(); // the clock of the loop pass: no reading a read
            if self.speed_dry {
                // the bytes of the first read after a pause are given at once: the measure starts
                // behind them
                self.speed_dry = false;
                self.speed_at = now;
                self.speed_bytes = 0;
            } else {
                self.speed_bytes += n as i64;
                let t = now - self.speed_at;
                if 10_000_000 <= t {
                    // what went since the last measure, over the time it took - waits of the
                    // transport and of the peer too
                    speed.store(crate::lib::adhoc::sys::per_second(self.speed_bytes, t), core::sync::atomic::Ordering::Relaxed);
                    self.speed_at = now;
                    self.speed_bytes = 0;
                }
            }
        }
        if self.dried {
            self.dried = false;
            self.speed_dry = true; // the next bytes start a new measure
        }
        n
    }

    /// A pack is being sent (`isOpen`).
    #[inline]
    pub fn is_open(&self) -> bool {
        self.in_pack
    }

    /// Drops the pack in flight (`Abandon` / `drop`).
    pub fn abandon(&mut self) {
        self.in_pack = false;
        self.switch = false;
        self.mode = mode::OK;
        self.u4 = 0;
        self.bytes_left = 0;
        self.str_phase = 0;
        self.str_partial = false;
        self.str_low = 0;
        self.set_level(0);
        self.depth = 1;
        // the sources of the streams and the file in flight go now
        if let Some(s) = self.streams.as_mut() {
            s.abandon();
        }
        self.strs = None;
        if let Some(c) = self.bytes_copy.take() {
            c.fail();
        }
    }

    /// Encodes ZigZag (`zig_zag`).
    #[inline(always)]
    pub fn zig_zag(src: i64, right: u32) -> u64 {
        ((src << 1) ^ (src >> right)) as u64
    }

    /// `Transmitter.Read`: serializes packs into `dst` until it is full or nothing is left. Returns
    /// the bytes written; 0 - a pack waits for room; -1 - nothing to send.
    pub fn read<H: TxHost>(&mut self, dst: &mut [u8], host: &mut H) -> isize {
        self.stages = H::chain;
        self.held = false;
        if self.switch {
            self.switch = false;
            self.clear = !self.clear; // the pack taken last starts here
        }
        let max = dst.len();
        let mut tx = Tx { buffer: dst, byte_: 0, byte_max: max, st: self };
        let mut copy_from = 0; // where the bytes of the pack being copied begin in this buffer
        while tx.byte_ < tx.byte_max {
            if !tx.st.in_pack {
                if !host.on_serializing() {
                    tx.st.dried = true;
                    if tx.st.clear {
                        if tx.byte_ != 0 {
                            break; // Pulse_ is sealed: not behind frames in the clear
                        }
                        tx.st.clear = false;
                    }
                    tx.byte_ += host.pulse(&mut tx.buffer[tx.byte_..tx.byte_max]); // the queue is empty: the line has been silent
                    break;
                }
                tx.st.in_pack = true;
                tx.st.guaranteed = host.guaranteed();
                tx.st.start();
                tx.st.depth = 1;
                tx.st.mode = mode::OK;
                copy_from = tx.byte_;
                host.serializing(tx.st);
                if !tx.st.in_pack {
                    continue; // the handler dropped it: its place goes with the next pack taken
                }
                if host.clear() != tx.st.clear {
                    if tx.byte_ != 0 {
                        tx.st.switch = true; // the bytes before are of the other kind: the pack goes in the next read
                        break;
                    }
                    tx.st.clear = !tx.st.clear;
                }
            } else if !tx.resume() {
                break;
            }
            tx.st.mode = mode::OK;
            tx.st.set_level(0);
            if !host.get_bytes(&mut tx) {
                break;
            }
            tx.st.in_pack = false;
            if let Some(c) = tx.st.bytes_copy.take() {
                c.done(&tx.buffer[copy_from..tx.byte_]);
            }
            host.on_serialized();
            host.serialized(tx.st);
        }
        if tx.st.in_pack {
            if let Some(c) = &tx.st.bytes_copy {
                c.pass(&tx.buffer[copy_from..tx.byte_]);
            }
        }
        let n = tx.byte_;
        if 0 < n {
            n as isize
        } else if self.in_pack {
            0
        } else {
            -1
        }
    }

    /// As [`read`](Self::read), but stops behind the end of a pack: the framing puts the CRC there.
    /// Returns the bytes written, whether a pack started in this call, and whether one ended - then
    /// it ends the written bytes. The bytes are -1 when nothing is to be sent.
    pub fn read_one<H: TxHost>(&mut self, dst: &mut [u8], host: &mut H) -> (isize, bool, bool) {
        self.stages = H::chain;
        self.held = false;
        if self.switch {
            self.switch = false;
            self.clear = !self.clear; // the pack taken last starts here
        }
        let max = dst.len();
        let mut started = false;
        let mut tx = Tx { buffer: dst, byte_: 0, byte_max: max, st: self };
        if tx.byte_ < tx.byte_max {
            if !tx.st.in_pack {
                while !tx.st.in_pack {
                    loop {
                        if !host.on_serializing() {
                            tx.st.dried = true;
                            if !tx.st.journal_only && tx.st.before != 1 {
                                // the queue is empty: the line has been silent - a pack of its own, of no
                                // guarantee, sealed: not behind frames in the clear
                                let n = host.pulse(tx.buffer);
                                if 0 < n {
                                    tx.st.clear = false;
                                    tx.st.guaranteed = false;
                                    return (n as isize, true, true);
                                }
                            }
                            return (-1, false, false);
                        }
                        if !tx.st.journal_only || host.guaranteed() {
                            break;
                        }
                        // no socket, and the journal keeps guaranteed packs only: this one is never
                        // sent - the next take lets it go
                        on_error::tx(on_error::TxOnError::DiscardedOnClose, &format_args!("pack {} not sent: no socket, and the journal keeps guaranteed packs only", host.taken_id()));
                    }
                    tx.st.in_pack = true;
                    tx.st.guaranteed = host.guaranteed();
                    tx.st.start();
                    tx.st.depth = 1;
                    tx.st.mode = mode::OK;
                    host.serializing(tx.st); // the handler may drop it (`abandon`): the next one
                }
                started = true;
                let clear = host.clear();
                if 0 <= tx.st.before && (tx.st.before == 1) != clear {
                    tx.st.switch = clear != tx.st.clear; // the bytes before it are of the other kind: the pack goes from the next buffer on
                    return (0, true, false);
                }
                tx.st.clear = clear;
            } else if !tx.resume() {
                return (tx.byte_ as isize, false, false);
            }
            tx.st.mode = mode::OK;
            tx.st.set_level(0);
            if host.get_bytes(&mut tx) {
                tx.st.in_pack = false;
                let n = tx.byte_ as isize;
                if let Some(c) = tx.st.bytes_copy.take() {
                    c.done(&tx.buffer[..tx.byte_]); // one pack a call: from the start of the buffer
                }
                host.on_serialized();
                host.serialized(tx.st);
                return (n, started, true);
            }
        }
        if let Some(c) = &tx.st.bytes_copy {
            c.pass(&tx.buffer[..tx.byte_]);
        }
        (tx.byte_ as isize, started, false)
    }
}

impl Tx<'_> {
    /// Completes the value the previous buffer parked: false - this buffer has no room for it
    /// either.
    fn resume(&mut self) -> bool {
        match self.st.mode {
            mode::VAL4 => {
                if self.remaining() < self.st.bytes_left as usize {
                    return false;
                }
                let (v, b) = (self.st.u4, self.st.bytes_left);
                self.put_val4(v, b as usize);
            }
            mode::VAL8 => {
                if self.remaining() < self.st.bytes_left as usize {
                    return false;
                }
                let (v, b) = (self.st.u8, self.st.bytes_left);
                self.put_val8(v, b as usize);
            }
            mode::OK | mode::RETRY => {}
            _ => {
                // the other kinds through the slot the parking code set
                let resume = self.st.resume_cut;
                return resume(self);
            }
        }
        true
    }

    // the resumes of the values parked past 4 and 8 bytes, one per kind: named only by the code that parks the kind

    fn resume_val16(tx: &mut Tx<'_>) -> bool {
        if tx.remaining() < 16 {
            return false;
        }
        let (lo, hi) = (tx.st.u8, tx.st.u8_);
        tx.put_uint128((hi as u128) << 64 | lo as u128);
        true
    }

    fn resume_bits_bytes(tx: &mut Tx<'_>) -> bool {
        if tx.remaining() < tx.st.bits_transaction_bytes {
            return false;
        }
        tx.st.bits_byte = tx.byte_;
        tx.byte_ += 1;
        let (v, b) = (tx.st.u8, tx.st.bytes_left);
        tx.put_val8(v, b as usize);
        true
    }

    fn resume_bits_bytes16(tx: &mut Tx<'_>) -> bool {
        if tx.remaining() < tx.st.bits_transaction_bytes {
            return false;
        }
        tx.st.bits_byte = tx.byte_;
        tx.byte_ += 1;
        let (lo, hi) = (tx.st.u8, tx.st.u8_);
        tx.put_uint128((hi as u128) << 64 | lo as u128);
        true
    }

    fn resume_varint(tx: &mut Tx<'_>) -> bool {
        let v = tx.st.u8_;
        tx.varint(v)
    }

    fn resume_bits(tx: &mut Tx<'_>) -> bool {
        if tx.remaining() < tx.st.bits_transaction_bytes {
            return false;
        }
        tx.st.bits_byte = tx.byte_;
        tx.byte_ += 1;
        true
    }
}

/// A transmitter over one buffer.
pub struct Tx<'a> {
    pub buffer: &'a mut [u8],
    pub byte_: usize,
    pub byte_max: usize,
    st: &'a mut TxState,
}

impl Deref for Tx<'_> {
    type Target = TxState;
    #[inline(always)]
    fn deref(&self) -> &TxState {
        self.st
    }
}

impl DerefMut for Tx<'_> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut TxState {
        self.st
    }
}

macro_rules! put_fixed {
    ($put:ident, $put_c:ident, $t:ty, $bytes:expr, $val:ident) => {
        /// Writes the value; the room is allocated already.
        #[inline(always)]
        pub fn $put(&mut self, src: $t) {
            self.put_raw(src.to_le_bytes());
        }

        /// Writes the value, or parks it whole for the next buffer and goes on at `next_case`.
        #[inline(always)]
        pub fn $put_c(&mut self, src: $t, next_case: u32) -> bool {
            if $bytes <= self.remaining() {
                self.$put(src);
                return true;
            }
            self.$val(src as _, $bytes, next_case);
            false
        }
    };
}

impl<'a> Tx<'a> {
    /// A transmitter of `st` over one `buffer`, the pack all in it; a pack over buffers one after
    /// another - [`Virtual`].
    pub fn new(buffer: &'a mut [u8], st: &'a mut TxState) -> Self {
        let n = buffer.len();
        Self { buffer, byte_: 0, byte_max: n, st }
    }

    #[inline(always)]
    pub fn remaining(&self) -> usize {
        self.byte_max - self.byte_
    }

    #[inline(always)]
    pub fn slot(&mut self) -> &mut TxSlot {
        // SAFETY: `level` < the slots there - `put_bytes` grows them before it goes down a level. A core of a host with no
        // collection field: the generated code touches only the core, the bytes of a whole slot are there ( `TxCores` ).
        unsafe { &mut *self.st.levels.slot.cast::<TxSlot>() }
    }

    /// The outer index of the level (`slot().index0`) through a shared borrow: an item of a
    /// multi-dimensional field is taken with it inside the arguments of a call on the same
    /// transmitter / receiver.
    #[inline(always)]
    pub fn index0(&self) -> usize {
        // SAFETY: as in `slot`
        unsafe { (*self.st.levels.slot).index0 as usize }
    }

    #[inline(always)]
    pub fn state(&self) -> u32 {
        // SAFETY: as in `slot`
        unsafe { (*self.st.levels.slot).state }
    }

    #[inline(always)]
    pub fn set_state(&mut self, state: u32) {
        self.slot().state = state;
    }

    #[inline(always)]
    pub fn retry_at(&mut self, the_case: u32) {
        self.slot().state = the_case;
        self.st.mode = mode::RETRY;
    }

    /// The pack has nothing to give now (a relay waiting for its inbound side): the transmitter
    /// stops here, and whoever has the bytes wakes it.
    #[inline]
    pub fn hold(&mut self) {
        self.st.held = true;
        self.st.mode = mode::RETRY;
    }

    /// `bytes` of room, or the retry at `this_case` (`Allocate`).
    #[inline(always)]
    pub fn allocate(&mut self, bytes: usize, this_case: u32) -> bool {
        self.slot().state = this_case;
        if bytes <= self.remaining() {
            return true;
        }
        self.st.mode = mode::RETRY;
        false
    }

    // window

    /// The room of the buffer from the cursor, up to `bytes`, to write a one-byte array in place:
    /// closed with [`window_done`](Self::window_done).
    #[inline]
    pub fn window(&mut self, bytes: usize) -> &mut [u8] {
        let n = bytes.min(self.byte_max - self.byte_);
        &mut self.buffer[self.byte_..self.byte_ + n]
    }

    /// `written` bytes of the window are written: the cursor past them; fewer than `asked` - the
    /// buffer is full, the retry at `retry_case`.
    #[inline]
    pub fn window_done(&mut self, written: usize, asked: usize, retry_case: u32) -> usize {
        self.byte_ += written;
        if written < asked {
            self.retry_at(retry_case);
        }
        written
    }

    // nested

    /// [`put_bytes`](Self::put_bytes) with `u8` set to `src` first: the value the nested pack
    /// serializes.
    #[inline]
    pub fn put_bytes_u8<S: BytesSrc + ?Sized>(&mut self, src: u64, handler: &S, this_case: u32) -> bool {
        self.st.u8 = src;
        self.put_bytes(handler, this_case)
    }

    /// A nested pack of at most `max` bytes goes in place, with no level of its own: no nested pack of
    /// this level is cut by a buffer ( [`put_bytes`](Self::put_bytes) resumes that one ) and the buffer
    /// has room for `max` bytes.
    #[inline(always)]
    pub fn fits(&self, max: usize) -> bool {
        self.st.depth <= self.st.level + 1 && max <= self.byte_max - self.byte_
    }

    /// A pack nested in the one being sent: one level down. `this_case` - the case of the pack that
    /// calls it. A nested pack starts at case 1: its id (case 0) goes only with a pack sent on its
    /// own.
    pub fn put_bytes<S: BytesSrc + ?Sized>(&mut self, src: &S, this_case: u32) -> bool {
        let parent = self.down();
        let done = src.get_bytes(self);
        self.up(parent, done, this_case)
    }

    /// One level down for a nested pack (`put_bytes`): the level it was at. Not generic - on a
    /// machine with no OS one copy serves every pack.
    #[cfg_attr(target_os = "none", inline(never))]
    #[cfg_attr(not(target_os = "none"), inline(always))]
    fn down(&mut self) -> usize {
        let parent = self.st.level;
        let level = parent + 1;
        if self.st.depth <= level {
            self.st.ensure(level);
            self.st.slot_at(level).state = 1;
            self.st.depth = level + 1;
        }
        self.st.level = level;
        self.st.levels.next();
        parent
    }

    /// Back up from a nested pack (`put_bytes`): `done` - it is out whole; else the pack that
    /// calls it goes on at `this_case`.
    #[cfg_attr(target_os = "none", inline(never))]
    #[cfg_attr(not(target_os = "none"), inline(always))]
    fn up(&mut self, parent: usize, done: bool, this_case: u32) -> bool {
        if done {
            self.st.level = parent;
            self.st.levels.previous();
            self.st.depth = parent + 1;
            return true;
        }
        self.st.slot_at(parent).state = this_case;
        false
    }

    // chains

    /// The same transmitter over another buffer: a stage of a chain takes the bytes of the stages
    /// nearer the leaf there.
    #[inline]
    pub fn sub<'b>(&'b mut self, buffer: &'b mut [u8]) -> Tx<'b> {
        let n = buffer.len();
        Tx { buffer, byte_: 0, byte_max: n, st: &mut *self.st } // the stage writes what it is given
    }

    // nulls

    /// The byte of the null fields: room for it and its first bits (`init_fields_nulls`).
    #[inline]
    pub fn init_fields_nulls(&mut self, field0_bit: i32, this_case: u32) -> bool {
        if !self.allocate(1, this_case) {
            return false;
        }
        self.slot().fields_nulls = field0_bit;
        true
    }

    #[inline(always)]
    pub fn set_fields_nulls(&mut self, field: i32) {
        self.slot().fields_nulls |= field;
    }

    #[inline(always)]
    pub fn flush_fields_nulls(&mut self) {
        let b = self.slot().fields_nulls as u8;
        self.put_byte(b);
    }

    #[inline(always)]
    pub fn is_null(&mut self, field: i32) -> bool {
        self.slot().fields_nulls & field == 0
    }

    // values

    #[cold]
    #[inline(never)]
    fn park4(&mut self, src: u32, bytes: usize, next_case: u32) {
        self.slot().state = next_case;
        self.st.bytes_left = bytes as i32;
        self.st.u4 = src;
        self.st.mode = mode::VAL4;
    }

    #[cold]
    #[inline(never)]
    fn park8(&mut self, src: u64, bytes: usize, next_case: u32) {
        self.slot().state = next_case;
        self.st.bytes_left = bytes as i32;
        self.st.u8 = src;
        self.st.mode = mode::VAL8;
    }

    /// `Int128` / `UInt128` parked whole: 16 bytes, little-endian, the low 8 first.
    #[cold]
    #[inline(never)]
    fn park16(&mut self, src: u128, bytes: usize, next_case: u32) {
        self.slot().state = next_case;
        self.st.bytes_left = bytes as i32;
        self.st.u8 = src as u64;
        self.st.u8_ = (src >> 64) as u64;
        self.st.mode = mode::VAL16;
        self.st.resume_cut = Self::resume_val16;
    }

    #[inline(always)]
    pub fn put_bool(&mut self, src: bool) {
        self.put_byte(src as u8);
    }
    #[inline(always)]
    pub fn put_bool_c(&mut self, src: bool, next_case: u32) -> bool {
        self.put_byte_c(src as u8, next_case)
    }
    #[inline(always)]
    pub fn put_sbyte(&mut self, src: i8) {
        self.put_byte(src as u8);
    }
    #[inline(always)]
    pub fn put_sbyte_c(&mut self, src: i8, next_case: u32) -> bool {
        self.put_byte_c(src as u8, next_case)
    }
    /// The bytes of a value whose room is made already ( `allocate`, `remaining` ): no second check.
    #[inline(always)]
    fn put_raw<const N: usize>(&mut self, b: [u8; N]) {
        debug_assert!(self.byte_ + N <= self.byte_max && self.byte_max <= self.buffer.len());
        // SAFETY: the caller made the room: `byte_ + N <= byte_max`; `byte_max` is never past the
        // end of `buffer` - it is set from its length ( `new`, `sub`, `read` ) and only narrowed
        // ( a stream, a tunnel )
        unsafe { (self.buffer.as_mut_ptr().add(self.byte_) as *mut [u8; N]).write_unaligned(b) };
        self.byte_ += N;
    }

    #[inline(always)]
    pub fn put_byte(&mut self, src: u8) {
        self.put_raw([src]);
    }
    #[inline(always)]
    pub fn put_byte_c(&mut self, src: u8, next_case: u32) -> bool {
        if self.byte_ < self.byte_max {
            self.put_byte(src);
            return true;
        }
        self.park4(src as u32, 1, next_case);
        false
    }

    put_fixed!(put_ushort, put_ushort_c, u16, 2, park4);
    put_fixed!(put_short, put_short_c, i16, 2, park4_i16);
    put_fixed!(put_uint, put_uint_c, u32, 4, park4);
    put_fixed!(put_int, put_int_c, i32, 4, park4_i32);
    put_fixed!(put_ulong, put_ulong_c, u64, 8, park8);
    put_fixed!(put_long, put_long_c, i64, 8, park8_i64);
    put_fixed!(put_uint128, put_uint128_c, u128, 16, park16);
    put_fixed!(put_int128, put_int128_c, i128, 16, park16_i128);

    #[inline(always)]
    pub fn put_char(&mut self, src: u16) {
        self.put_ushort(src);
    }
    #[inline(always)]
    pub fn put_char_c(&mut self, src: u16, next_case: u32) -> bool {
        self.put_ushort_c(src, next_case)
    }
    #[inline(always)]
    pub fn put_float(&mut self, src: f32) {
        self.put_uint(src.to_bits());
    }
    #[inline(always)]
    pub fn put_float_c(&mut self, src: f32, next_case: u32) -> bool {
        self.put_uint_c(src.to_bits(), next_case)
    }
    #[inline(always)]
    pub fn put_double(&mut self, src: f64) {
        self.put_ulong(src.to_bits());
    }
    #[inline(always)]
    pub fn put_double_c(&mut self, src: f64, next_case: u32) -> bool {
        self.put_ulong_c(src.to_bits(), next_case)
    }

    fn park4_i16(&mut self, src: i16, bytes: usize, next_case: u32) {
        self.park4(src as u16 as u32, bytes, next_case)
    }
    fn park4_i32(&mut self, src: i32, bytes: usize, next_case: u32) {
        self.park4(src as u32, bytes, next_case)
    }
    fn park8_i64(&mut self, src: i64, bytes: usize, next_case: u32) {
        self.park8(src as u64, bytes, next_case)
    }
    fn park16_i128(&mut self, src: i128, bytes: usize, next_case: u32) {
        self.park16(src as u128, bytes, next_case)
    }

    /// `bytes` (1..=4) of `src` little-endian; the room is there.
    #[inline(always)]
    pub fn put_val4(&mut self, src: u32, bytes: usize) {
        self.put_val8(src as u64, bytes)
    }

    /// `bytes` (1..=8) of `src` little-endian; the room is there.
    #[inline(always)]
    pub fn put_val8(&mut self, src: u64, bytes: usize) {
        let at = self.byte_;
        debug_assert!(at + bytes <= self.byte_max && self.byte_max <= self.buffer.len() && bytes <= 8);
        let w = src.to_le_bytes();
        // SAFETY: the room of `bytes` is made ( `allocate`, `remaining` ), `byte_max` is in `buffer`
        // ( `put_raw` ); the whole word only when it fits before `byte_max` - the bytes past `bytes`
        // land in the free part of the window and are not counted
        unsafe {
            let p = self.buffer.as_mut_ptr().add(at);
            if at + 8 <= self.byte_max {
                (p as *mut [u8; 8]).write_unaligned(w);
            } else {
                core::ptr::copy_nonoverlapping(w.as_ptr(), p, bytes);
            }
        }
        self.byte_ = at + bytes;
    }

    /// `bytes` (1..=8) of `src`, or the whole value parked (`put_val(ulong, int, uint)`).
    #[inline(always)]
    pub fn put_val(&mut self, src: u64, bytes: usize, next_field_case: u32) -> bool {
        if self.remaining() < bytes {
            self.park8(src, bytes, next_field_case);
            return false;
        }
        self.put_val8(src, bytes);
        true
    }

    // bytes

    /// The items of an array of numbers, little-endian: one copy on a little-endian machine
    /// (`put_short` … in a loop). The caller has made the room: `size_of_val(src) <= remaining()`.
    #[inline]
    pub fn put_le<T: Le>(&mut self, src: &[T]) {
        let n = core::mem::size_of_val(src);
        let dst = &mut self.buffer[self.byte_..self.byte_ + n];
        #[cfg(target_endian = "little")]
        // SAFETY: `Le` - the bytes of the values are their little-endian encoding; `dst` is `n`
        // bytes, apart from `src`.
        unsafe {
            core::ptr::copy_nonoverlapping(src.as_ptr() as *const u8, dst.as_mut_ptr(), n)
        };
        #[cfg(not(target_endian = "little"))]
        for (d, v) in dst.chunks_exact_mut(core::mem::size_of::<T>()).zip(src) {
            v.to_le_bytes_into(d);
        }
        self.byte_ += n;
    }

    /// As many bytes of `src` as fit; fewer - the retry at `retry_case`
    /// (`put(byte[], int, int, uint)`).
    pub fn put_slice(&mut self, src: &[u8], retry_case: u32) -> usize {
        let mut n = src.len();
        if self.remaining() < n {
            n = self.remaining();
            self.retry_at(retry_case);
        }
        self.buffer[self.byte_..self.byte_ + n].copy_from_slice(&src[..n]);
        self.byte_ += n;
        n
    }

    // file

    // varint

    /// A varint, or the rest of it parked (`put_varint`).
    #[inline]
    pub fn put_varint(&mut self, src: u64, next_case: u32) -> bool {
        if self.varint(src) {
            return true;
        }
        self.slot().state = next_case;
        self.st.mode = mode::VARINT;
        self.st.resume_cut = Self::resume_varint;
        false
    }

    /// Writes the varint of `src` as far as the buffer goes; false - the rest is in `u8_`.
    #[inline]
    pub fn varint(&mut self, mut src: u64) -> bool {
        let mut pos = self.byte_;
        let max = self.byte_max;
        if src < 0x80 && pos < max {
            // SAFETY: `pos < byte_max <= buffer.len()` ( `put_raw` )
            unsafe { *self.buffer.get_unchecked_mut(pos) = src as u8 }; // the common case: one byte
            self.byte_ = pos + 1;
            return true;
        }
        if src < 1 << 56 && 8 <= max - pos {
            // up to 8 bytes of the varint in one register, one store: the 7-bit groups spread to
            // bytes without a loop
            let n = ((64 - src.leading_zeros() as usize) + 6) / 7;
            let mut x = src;
            x = (x & 0x0FFF_FFFF) | ((x << 4) & 0x0FFF_FFFF_0000_0000);
            x = (x & 0x0000_3FFF_0000_3FFF) | ((x << 2) & 0x3FFF_0000_3FFF_0000);
            x = (x & 0x007F_007F_007F_007F) | ((x << 1) & 0x7F00_7F00_7F00_7F00);
            x |= 0x8080_8080_8080_8080 & ((1u64 << (8 * (n - 1))) - 1); // the continuation bits of all but the last byte
            // SAFETY: `pos + 8 <= byte_max <= buffer.len()` ( `put_raw` )
            unsafe { (self.buffer.as_mut_ptr().add(pos) as *mut [u8; 8]).write_unaligned(x.to_le_bytes()) };
            self.byte_ = pos + n;
            return true;
        }
        while pos < max {
            if src < 0x80 {
                self.buffer[pos] = src as u8;
                self.byte_ = pos + 1;
                return true;
            }
            self.buffer[pos] = 0x80 | src as u8;
            pos += 1;
            src >>= 7;
        }
        self.byte_ = pos;
        self.st.u8_ = src;
        false
    }

    // bits

    /// A bit transaction: `transaction_bytes` of room, its first byte reserved (`init_bits`).
    #[inline(always)]
    pub fn init_bits(&mut self, transaction_bytes: usize, this_case: u32) -> bool {
        self.st.bits_transaction_bytes = transaction_bytes;
        if self.remaining() < transaction_bytes {
            self.slot().state = this_case;
            self.st.mode = mode::RETRY;
            return false;
        }
        self.st.bits = 0;
        self.st.bit = 0;
        self.st.bits_byte = self.byte_;
        self.byte_ += 1;
        true
    }

    /// A bit transaction going on after a retry (`init_bits_`).
    pub fn init_bits_(&mut self, transaction_bytes: usize, this_case: u32) -> bool {
        self.st.bits_transaction_bytes = transaction_bytes;
        if transaction_bytes <= self.remaining() {
            return true;
        }
        self.slot().state = this_case;
        self.byte_ = self.st.bits_byte;
        self.st.mode = mode::BITS;
        self.st.resume_cut = Self::resume_bits;
        false
    }

    /// `len_bits` of `src`; the room of the transaction is there (`put_bits(int, int)`).
    #[inline(always)]
    pub fn put_bits(&mut self, src: u32, len_bits: i32) {
        let st = &mut *self.st;
        st.bits |= src << st.bit;
        st.bit += len_bits;
        if st.bit < 9 {
            return;
        }
        self.buffer[st.bits_byte] = st.bits as u8;
        st.bits >>= 8;
        st.bit -= 8;
        st.bits_byte = self.byte_;
        if self.byte_ < self.byte_max {
            self.byte_ += 1;
        }
    }

    /// `len_bits` of `src`; false - the transaction has no room left, it goes on at
    /// `continue_at_case`.
    #[inline(always)]
    pub fn put_bits_c(&mut self, src: u32, len_bits: i32, continue_at_case: u32) -> bool {
        let st = &mut *self.st;
        st.bits |= src << st.bit;
        st.bit += len_bits;
        if st.bit < 9 {
            return true;
        }
        self.buffer[st.bits_byte] = st.bits as u8;
        st.bits >>= 8;
        st.bit -= 8;
        if self.byte_max - self.byte_ < st.bits_transaction_bytes {
            self.slot().state = continue_at_case;
            return false;
        }
        self.st.bits_byte = self.byte_;
        self.byte_ += 1;
        true
    }

    #[inline(always)]
    pub fn put_bool_bit(&mut self, src: bool) {
        self.put_bits(src as u32, 1);
    }

    /// A bool in one bit; false - the transaction has no room left, it goes on at
    /// `continue_at_case` (`put_bits(bool, uint)`).
    #[inline(always)]
    pub fn put_bool_bit_c(&mut self, src: bool, continue_at_case: u32) -> bool {
        self.put_bits_c(src as u32, 1, continue_at_case)
    }

    /// A nullable bool in two bits: 00 null, 10 false, 11 true.
    #[inline(always)]
    pub fn put_nullable_bool_bits(&mut self, src: Option<bool>) {
        self.put_bits(
            match src {
                None => 0,
                Some(false) => 2,
                Some(true) => 3,
            },
            2,
        );
    }

    /// Ends the bit transaction (`end_bits`).
    #[inline(always)]
    pub fn end_bits(&mut self) {
        if 0 < self.st.bit {
            self.buffer[self.st.bits_byte] = self.st.bits as u8;
        } else {
            self.byte_ = self.st.bits_byte;
        }
    }

    pub fn put_nulls(&mut self, nulls: u32, nulls_bits: i32, continue_at_case: u32) -> bool {
        if self.put_bits_c(nulls, nulls_bits, continue_at_case) {
            return true;
        }
        self.st.mode = mode::BITS;
        self.st.resume_cut = Self::resume_bits;
        false
    }

    pub fn continue_bits_at(&mut self, continue_at_case: u32) {
        self.slot().state = continue_at_case;
        self.byte_ = self.st.bits_byte;
        self.st.mode = mode::BITS;
        self.st.resume_cut = Self::resume_bits;
    }

    /// `info_bits` of `info`, then `value_bytes` of `value` (`put_bits_bytes`).
    pub fn put_bits_bytes(&mut self, info: u32, info_bits: i32, value: u64, value_bytes: usize, continue_at_case: u32) -> bool {
        if self.put_bits_c(info, info_bits, continue_at_case) {
            self.put_val8(value, value_bytes);
            return true;
        }
        self.st.u8 = value;
        self.st.bytes_left = value_bytes as i32;
        self.st.mode = mode::BITS_BYTES;
        self.st.resume_cut = Self::resume_bits_bytes;
        false
    }

    /// As [`put_bits_bytes`](Self::put_bits_bytes), the 16 bytes of an `Int128` / `UInt128`:
    /// little-endian, the low 8 first.
    pub fn put_bits_bytes16(&mut self, info: u32, info_bits: i32, value: u128, continue_at_case: u32) -> bool {
        if self.put_bits_c(info, info_bits, continue_at_case) {
            self.put_uint128(value);
            return true;
        }
        self.st.u8 = value as u64;
        self.st.u8_ = (value >> 64) as u64;
        self.st.mode = mode::BITS_BYTES16;
        self.st.resume_cut = Self::resume_bits_bytes16;
        false
    }

    /// As [`put_bits_bytes`](Self::put_bits_bytes), the bits of a `f64`
    /// (`put_bits_bytes(int, int, double, int, uint)`).
    #[inline(always)]
    pub fn put_bits_bytes_f64(&mut self, info: u32, info_bits: i32, value: f64, value_bytes: usize, continue_at_case: u32) -> bool {
        self.put_bits_bytes(info, info_bits, value.to_bits(), value_bytes, continue_at_case)
    }

    /// As [`put_bits_bytes`](Self::put_bits_bytes), the bits of a `f32`
    /// (`put_bits_bytes(int, int, float, int, uint)`).
    #[inline(always)]
    pub fn put_bits_bytes_f32(&mut self, info: u32, info_bits: i32, value: f32, value_bytes: usize, continue_at_case: u32) -> bool {
        self.put_bits_bytes(info, info_bits, value.to_bits() as u64, value_bytes, continue_at_case)
    }

    #[inline(always)]
    fn byte_count(src: u64, min: usize) -> usize {
        (((63 - (src | 1).leading_zeros()) >> 3) as usize + 1).min(min)
    }

    pub fn put_varint21(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 2);
        self.put_bits_bytes(bytes as u32 - 1, 1, src, bytes, continue_at_case)
    }
    pub fn put_varint21_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 2);
        self.put_bits_bytes((bytes as u32 - 1) << nulls_bits | nulls, nulls_bits + 1, src, bytes, continue_at_case)
    }
    pub fn put_varint32(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 3);
        self.put_bits_bytes(bytes as u32, 2, src, bytes, continue_at_case)
    }
    pub fn put_varint32_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 3);
        self.put_bits_bytes((bytes as u32) << nulls_bits | nulls, nulls_bits + 2, src, bytes, continue_at_case)
    }
    pub fn put_varint42(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 4);
        self.put_bits_bytes(bytes as u32 - 1, 2, src, bytes, continue_at_case)
    }
    pub fn put_varint42_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 4);
        self.put_bits_bytes((bytes as u32 - 1) << nulls_bits | nulls, nulls_bits + 2, src, bytes, continue_at_case)
    }
    pub fn put_varint73(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 7);
        self.put_bits_bytes(bytes as u32, 3, src, bytes, continue_at_case)
    }
    pub fn put_varint73_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 7);
        self.put_bits_bytes((bytes as u32) << nulls_bits | nulls, nulls_bits + 3, src, bytes, continue_at_case)
    }
    pub fn put_varint83(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 8);
        self.put_bits_bytes(bytes as u32 - 1, 3, src, bytes, continue_at_case)
    }
    pub fn put_varint83_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 8);
        self.put_bits_bytes((bytes as u32 - 1) << nulls_bits | nulls, nulls_bits + 3, src, bytes, continue_at_case)
    }
    pub fn put_varint84(&mut self, src: u64, continue_at_case: u32) -> bool {
        let bytes = Self::byte_count(src, 8);
        self.put_bits_bytes(bytes as u32, 4, src, bytes, continue_at_case)
    }
    pub fn put_varint84_nulls(&mut self, src: u64, continue_at_case: u32, nulls: u32, nulls_bits: i32) -> bool {
        let bytes = Self::byte_count(src, 8);
        self.put_bits_bytes((bytes as u32) << nulls_bits | nulls, nulls_bits + 4, src, bytes, continue_at_case)
    }

    /// Optional items, a group of 8: its first byte holds their nulls, their values go right after -
    /// the stream is on a byte boundary and `need` bytes are there: the first byte reserved.
    #[inline(always)]
    pub fn nulls_group_open(&mut self, need: usize) -> bool {
        let st = &mut *self.st;
        if st.bit & 7 != 0 {
            return false;
        }
        let pos = if st.bit == 0 { st.bits_byte } else { self.byte_ };
        if self.byte_max - pos < need {
            return false;
        }
        if st.bit != 0 {
            self.buffer[st.bits_byte] = st.bits as u8;
        }
        st.bits = 0;
        st.bit = 0;
        self.byte_ = pos;
        true
    }

    /// The groups are written up to `byte_`: the bit stream goes on behind them; false - no room for
    /// its next transaction, it goes on at `this_case`.
    #[inline(always)]
    pub fn nulls_group_close(&mut self, need: usize, this_case: u32) -> bool {
        let pos = self.byte_;
        self.bits_reserve(pos);
        if self.byte_max - pos < need {
            self.continue_bits_at(this_case);
            return false;
        }
        true
    }

    /// Room for a chunk of bit items an abstract pack hands one by one (`bits8`).
    pub fn bits8(&mut self, items: i32, bits_per_item: i32) -> i32 {
        if self.st.bit & 7 != 0 {
            return 0;
        }
        let pos = self.bits_flush();
        let mut n = (items.min(64 / bits_per_item) as i64).min((((self.byte_max - pos) as i64) << 3) / bits_per_item as i64) as i32;
        n -= n % (8 >> bits_per_item.trailing_zeros());
        if n <= 0 {
            self.bits_reserve(pos);
            return 0;
        }
        self.st.bits8_at = pos;
        n
    }

    /// Writes the chunk `bits8` made room for.
    pub fn bits8_put(&mut self, items: u64, n: i32, bits_per_item: i32) {
        let bytes = (n * bits_per_item >> 3) as usize;
        let at = self.st.bits8_at;
        self.buffer[at..at + bytes].copy_from_slice(&items.to_le_bytes()[..bytes]);
        self.bits_reserve(at + bytes);
    }

    fn bits_flush(&mut self) -> usize {
        if self.st.bit == 0 {
            return self.st.bits_byte;
        }
        self.buffer[self.st.bits_byte] = self.st.bits as u8;
        self.byte_
    }

    fn bits_reserve(&mut self, pos: usize) {
        self.st.bits = 0;
        self.st.bit = 0;
        self.st.bits_byte = pos;
        self.byte_ = if pos < self.byte_max { pos + 1 } else { pos };
    }

    // string

}

/// A one-shot transmitter of one pack (`Transmitter.Virtual`): it serializes the pack set by
/// [`set_bytes_src`](Self::set_bytes_src) into the buffers [`read`](Self::read) is given, one after
/// another, of any size - into a file, a byte array, a test - with no connection.
pub struct Virtual<S: BytesSrc> {
    st: TxState,
    one: One<S>,
}

/// The pack of a [`Virtual`]: gone once serialized.
struct One<S>(Option<S>);

impl<S: BytesSrc> TxHost for One<S> {
    type TxSlots = TxWhole<1, { crate::lib::adhoc::connection::levels::DEPTH_MAX }>;
    #[inline]
    fn on_serializing(&mut self) -> bool {
        self.0.is_some()
    }
    #[inline]
    fn get_bytes(&mut self, dst: &mut Tx<'_>) -> bool {
        self.0.as_ref().is_none_or(|s| s.get_bytes(dst))
    }
    #[inline]
    fn on_serialized(&mut self) {
        self.0 = None;
    }
}

impl<S: BytesSrc> Default for Virtual<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: BytesSrc> Virtual<S> {
    pub fn new() -> Self {
        Self { st: TxState::new(), one: One(None) }
    }

    /// The pack to serialize: before [`read`](Self::read). A pack in progress is dropped.
    pub fn set_bytes_src(&mut self, src: S) {
        self.st.abandon();
        self.one.0 = Some(src);
    }

    /// The bytes of the pack into `dst`, from where the previous buffer stopped. Returns the bytes
    /// written; 0 - `dst` has no room for the next value; -1 - the pack is out whole, or none is
    /// set.
    #[inline]
    pub fn read(&mut self, dst: &mut [u8]) -> isize {
        self.st.read(dst, &mut self.one)
    }

    /// The pack is out whole, or none is set (`IsIdle`).
    #[inline]
    pub fn is_idle(&self) -> bool {
        self.one.0.is_none()
    }

    /// Drops the pack, and the part of it not written yet (`Reset_`).
    pub fn reset(&mut self) {
        self.st.abandon();
        self.one.0 = None;
    }
}

/// The packs a connection `T` queued, straight into the pump's output buffer, with no framing.
pub struct Transmitter<T: 'static>
where
    for<'a> &'a T: TxHost,
{
    conn: alloc::sync::Arc<T>,
    /// The slots of `tx`: lent to it at each call ( the transmitter moves with them ).
    slots: <&'static T as TxHost>::TxSlots,
    tx: TxState,
}

impl<T: 'static> Transmitter<T>
where
    for<'a> &'a T: TxHost,
{
    pub fn new(conn: alloc::sync::Arc<T>) -> Self {
        Self { conn, slots: Default::default(), tx: TxState::keyed_own(None, false) }
    }

    /// The transmitter of a connection, as [`new`](Self::new) with the keys of its session ( [`keys`](Self::keys) ) and the keys
    /// of its Envelope stages ( [`envelope`](Self::envelope) ): made in its place on the heap - no copy of it on the stack, no
    /// keys made to be replaced.
    pub fn boxed(conn: alloc::sync::Arc<T>, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>, envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>) -> Box<Self> {
        let mut b = Box::<Self>::new_uninit();
        b.write(Self { conn, slots: Default::default(), tx: TxState::keyed_own(keys, false) });
        // SAFETY: written whole just above
        let mut t = unsafe { b.assume_init() };
        t.tx.envelope = envelope;
        t
    }

    /// The keys of the session: a ChaCha20 stage of a pack chain takes the newest there.
    pub fn keys(mut self, keys: alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>) -> Self {
        self.tx.keys = Some(keys);
        self
    }

    /// The keys of the Envelope stages of the connection ( [`crate::lib::chain::Envelope`] ).
    pub fn envelope(mut self, envelope: alloc::sync::Arc<dyn core::any::Any + Send + Sync>) -> Self {
        self.tx.envelope = Some(envelope);
        self
    }
}

impl<T: Send + Sync + 'static> crate::lib::adhoc::BytesSrc for Transmitter<T>
where
    for<'a> &'a T: TxHost,
{
    #[inline]
    fn at_boundary(&self) -> bool {
        !self.tx.is_open()
    }

    #[inline]
    fn read(&mut self, dst: &mut [u8]) -> isize {
        self.tx.lend(crate::lib::adhoc::connection::levels::Lend::lend(&mut self.slots));
        let mut host: &T = &self.conn;
        let n = self.tx.read(dst, &mut host);
        self.tx.gave(n, host.speed())
    }

    #[inline]
    fn clear(&self) -> bool {
        self.tx.clear
    }

    /// The pack in flight is dropped, the stream goes on with the next one.
    #[inline]
    fn abandon(&mut self) {
        self.tx.abandon();
    }
}

pub mod broadcaster;
#[path = "tx_on_error.rs"]
pub mod on_error;
#[cfg(not(target_os = "none"))]
pub mod resumable;
// the strings of packs: the core never names them; not `string` - the name of `alloc::string`
#[path = "tx_string.rs"]
mod strings;
