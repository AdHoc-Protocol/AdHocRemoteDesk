// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Incremental packet decoding over successive byte windows.
//!
//! [`RxState`] retains partially decoded values, strings, and nested packet slots between calls.
//! [`Rx`] borrows that state together with the current input window and dereferences to it for
//! field access. Packet implementations consume the window through [`BytesDst::put_bytes`].
//!
//! [`RxState::write`] reads a packet identifier, asks [`RxHost`] for its destination, and resumes
//! decoding. Nested packets are entered through [`Rx::try_get_bytes`], which continues the saved
//! slot at the next nesting level. Decoding can pause at any byte without collecting the entire
//! packet first.

use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use core::ops::{Deref, DerefMut};

use crate::lib::adhoc::chain::{self, Stage};

/// The streams, chains and files of a receive in flight, as the core sees them: made by the first of them ( `chunked::RxStreams` ),
/// so the core names none of their code. A receive with no stream field, no chain and no file never has one.
pub(crate) trait Streams: Send {
    /// The pack is abandoned: the sinks of the streams and the file in flight go unflushed, the hooks of the streams hear they
    /// were torn.
    fn abandon(&mut self);
}

/// What the receiver does with the next bytes.
pub mod mode {
    pub const OK: u8 = 0;
    pub const RETRY: u8 = 1;
    pub const VAL4: u8 = 2;
    pub const VAL8: u8 = 3;
    pub const INT1: u8 = 4;
    pub const INT2: u8 = 5;
    pub const INT4: u8 = 6;
    pub const LEN0: u8 = 7;
    pub const LEN1: u8 = 8;
    pub const LEN2: u8 = 9;
    pub const VARINT: u8 = 10;
    pub const STR: u8 = 11;
    /// A 16-byte value the window cut: the low half gathers in `u8`, the high one in `u8_`.
    pub const VAL16: u8 = 12;
}

/// Why the stream of a connection cannot be parsed any further.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxError {
    /// The pack id is of no pack this side receives.
    InvalidId(u32),
    /// A length, a count or a dimension above what the protocol allows.
    Overflow { got: u64, max: u64 },
    /// The bytes of a stream do not make what they carry: a stage could not take them, the stream
    /// was voided (`ABORT`) or ended before its pack.
    Broken(&'static str),
    /// A pack or an actor against the roles: the connection told the failure handler and reset.
    Denied,
}

impl core::fmt::Display for RxError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RxError::InvalidId(id) => write!(f, "unknown pack id {id}"),
            RxError::Overflow { got, max } => write!(f, "overflow: {got} > {max}"),
            RxError::Broken(why) => write!(f, "broken stream: {why}"),
            RxError::Denied => write!(f, "against the roles"),
        }
    }
}

impl core::error::Error for RxError {}

/// A received pack dropped before its handlers. No drop is silent: the failure handler of the host gets it ( the handler of
/// the errors of the receive when there is no transport ) - `e.downcast_ref::<Dropped>()` tells it from other failures.
///
/// [`Dropped::late`] - the pack came after its conversation had moved on: the peer sent it in a state this side has already
/// left ( [`DroppedReason::Epoch`] ), or to an instance that has ended ( [`DroppedReason::Gone`] ). That is the race the epoch
/// exists for, not a fault: log it quietly. Otherwise the actor refused the pack, or its key or signature is not of this
/// session ( [`DroppedReason::Refused`] ), or a guaranteed pack was cut by the loss of a connection and the journal of the
/// peer no longer holds it ( [`DroppedReason::Lost`] ) - worth attention. A value: the text is built only when shown. Its
/// `Debug` is its `Display`: an error passed on as `dyn Error` carries both, and a derived one links the builders of `core::fmt`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Dropped {
    /// The wire id of the pack; -1 when the pack is not known.
    pub id: i32,
    pub reason: DroppedReason,
    /// For [`DroppedReason::Epoch`]: the epoch the pack came with, the epoch of the state of its actor, the id of the actor.
    pub epoch: i32,
    pub expected: i32,
    pub actor: i32,
    /// For [`DroppedReason::Lost`]: the position of the journal of the peer its stream goes on from; -1 otherwise.
    pub position: i64,
}

/// Why a received pack is dropped ( [`Dropped`] ).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DroppedReason {
    /// The peer sent the pack in a state this side has already left.
    Epoch = 0,
    /// The pack is for an instance that has ended.
    Gone = 1,
    /// The actor refused the pack, or its key or signature is not of this session.
    Refused = 2,
    /// A guaranteed pack was cut by the loss of a connection, and the journal of the peer no longer holds its bytes.
    Lost = 3,
}

impl Dropped {
    pub const fn epoch(id: i32, epoch: i32, expected: i32, actor: i32) -> Self {
        Self { id, reason: DroppedReason::Epoch, epoch, expected, actor, position: -1 }
    }

    pub const fn gone(id: i32) -> Self {
        Self { id, reason: DroppedReason::Gone, epoch: 0, expected: 0, actor: -1, position: -1 }
    }

    pub const fn refused(id: i32) -> Self {
        Self { id, reason: DroppedReason::Refused, epoch: 0, expected: 0, actor: -1, position: -1 }
    }

    pub const fn lost(id: i32, position: i64) -> Self {
        Self { id, reason: DroppedReason::Lost, epoch: 0, expected: 0, actor: -1, position }
    }

    /// The pack came after its conversation had moved on: an expected race, not a fault.
    pub const fn late(&self) -> bool {
        matches!(self.reason, DroppedReason::Epoch | DroppedReason::Gone)
    }
}

impl core::fmt::Display for Dropped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // pieces and numbers one by one ( write_i64 ), no `write!`: the text of a dropped pack is the one a device with no OS
        // keeps ( External::failure takes it as `dyn Error` ) - it links neither `core::fmt::write` nor the numbers of `core`
        if self.id < 0 {
            f.write_str("The received pack is dropped: ")?
        } else {
            f.write_str("The received pack ")?;
            write_i64(f, self.id as i64)?;
            f.write_str(" is dropped: ")?
        }
        match self.reason {
            DroppedReason::Epoch => {
                f.write_str("its epoch ")?;
                write_i64(f, self.epoch as i64)?;
                f.write_str(" is not the epoch ")?;
                write_i64(f, self.expected as i64)?;
                f.write_str(" of the state of its actor ")?;
                write_i64(f, self.actor as i64)
            }
            DroppedReason::Gone => f.write_str("the instance it is addressed to is gone"),
            DroppedReason::Lost => {
                f.write_str("it was cut by the loss of a connection, and the journal of the peer does not hold its bytes: its stream goes on from ")?;
                write_i64(f, self.position)
            }
            DroppedReason::Refused => f.write_str("its actor refused it, or its key or signature is not of this session"),
        }
    }
}

impl core::fmt::Debug for Dropped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, f)
    }
}

/// `v` in decimal with no division of 64 bits: `core` writes an `i64` through one, which a target of 32 bits links from
/// `compiler_builtins` ( 470 bytes on Cortex-M ) - here four steps of 16 bits a digit, each a division of 32.
fn write_i64(f: &mut core::fmt::Formatter<'_>, v: i64) -> core::fmt::Result {
    let mut n = v.unsigned_abs();
    let mut buf = [0u8; 20];
    let mut at = buf.len();
    loop {
        let (mut q, mut r) = (0u64, 0u32);
        for s in [48u32, 32, 16, 0] {
            let cur = r << 16 | (n >> s) as u32 & 0xFFFF;
            q |= ((cur / 10) as u64) << s;
            r = cur % 10;
        }
        at -= 1;
        buf[at] = b'0' + r as u8;
        n = q;
        if n == 0 {
            break;
        }
    }
    if v < 0 {
        f.write_str("-")?;
    }
    // SAFETY: ASCII digits
    f.write_str(unsafe { core::str::from_utf8_unchecked(&buf[at..]) })
}

impl core::error::Error for Dropped {}

impl RxError {
    /// What the handler of the errors is told ([`on_error`]).
    pub fn code(&self) -> crate::lib::adhoc::connection::receiver::on_error::RxOnError {
        match self {
            RxError::InvalidId(_) => crate::lib::adhoc::connection::receiver::on_error::RxOnError::InvalidId,
            RxError::Overflow { .. } => crate::lib::adhoc::connection::receiver::on_error::RxOnError::Overflow,
            RxError::Broken(_) => crate::lib::adhoc::connection::receiver::on_error::RxOnError::BytesDistortion,
            RxError::Denied => crate::lib::adhoc::connection::receiver::on_error::RxOnError::Rejected,
        }
    }

    /// To the handler of the errors of the receive: where - the receive `src`, the pack in flight
    /// in it.
    #[cold]
    pub fn report(&self, src: &RxState) {
        if matches!(self, RxError::Denied) {
            return; // the failure handler has heard it
        }
        crate::lib::adhoc::connection::receiver::on_error::rx_at(self.code(), src, self, None);
    }
}

/// A pack on the heap as `_Allocator::DEFAULT.new_P` gives it.
#[inline]
pub fn leak<T>(pack: Box<T>) -> core::ptr::NonNull<T> {
    // SAFETY: `Box::into_raw` is never null
    unsafe { core::ptr::NonNull::new_unchecked(Box::into_raw(pack)) }
}

/// The end of a pack [`leak`] gave.
#[inline]
pub fn unleak<T>(pack: core::ptr::NonNull<T>) {
    // SAFETY: `leak` made it, the end is the only one
    drop(unsafe { Box::from_raw(pack.as_ptr()) });
}

/// The place of a received pack: where its bytes go, and how it ends. Dropped, it ends.
pub struct Ref<T> {
    pack: core::ptr::NonNull<T>,
    end: fn(core::ptr::NonNull<T>),
}

// SAFETY: the place is owned by this reference, as a `Box` owns its value
unsafe impl<T: Send> Send for Ref<T> {}

impl<T> Ref<T> {
    /// `pack` lives until `end` is called with it, by this reference only.
    #[inline]
    pub fn new(pack: core::ptr::NonNull<T>, end: fn(core::ptr::NonNull<T>)) -> Self {
        Self { pack, end }
    }
}

impl<T> core::ops::Deref for Ref<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: alive until the end, which only drop calls
        unsafe { self.pack.as_ref() }
    }
}

impl<T> core::ops::DerefMut for Ref<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: alive until the end, and this reference owns it
        unsafe { self.pack.as_mut() }
    }
}

impl<T> Drop for Ref<T> {
    #[inline]
    fn drop(&mut self) {
        (self.end)(self.pack)
    }
}

/// The field `new_P` of `_Allocator::DEFAULT`: what gives the place of a received pack. One load a pack. Only what the
/// application sets is kept here, the default is the generated code's: all zero, the static is in `.bss` - no copy of it in
/// the flash of a microcontroller.
pub struct Allocate<T> {
    set: core::sync::atomic::AtomicPtr<()>,
    _pack: core::marker::PhantomData<fn() -> core::ptr::NonNull<T>>,
}

impl<T> Allocate<T> {
    pub const fn new() -> Self {
        Self { set: core::sync::atomic::AtomicPtr::new(core::ptr::null_mut()), _pack: core::marker::PhantomData }
    }

    /// Assigns what gives the place: `scope` is the connection, `downcast_ref` gets it.
    pub fn set(&self, make: fn(&dyn core::any::Any) -> core::ptr::NonNull<T>) {
        self.set.store(make as *mut (), core::sync::atomic::Ordering::Release);
    }

    /// The place of a pack about to be received: `default` - when the application set none.
    #[inline]
    pub fn make(&self, scope: &dyn core::any::Any, default: fn(&dyn core::any::Any) -> core::ptr::NonNull<T>) -> core::ptr::NonNull<T> {
        let p = self.set.load(core::sync::atomic::Ordering::Acquire);
        if p.is_null() {
            return default(scope);
        }
        // SAFETY: only `set` stores here, a function of this type
        let make = unsafe { core::mem::transmute::<*mut (), fn(&dyn core::any::Any) -> core::ptr::NonNull<T>>(p) };
        make(scope)
    }
}

/// The field `free_P` of `_Allocator::DEFAULT`: the end of the place `new_P` gave. All zero, as [`Allocate`].
pub struct Free<T> {
    set: core::sync::atomic::AtomicPtr<()>,
    _pack: core::marker::PhantomData<fn(core::ptr::NonNull<T>)>,
}

impl<T> Free<T> {
    pub const fn new() -> Self {
        Self { set: core::sync::atomic::AtomicPtr::new(core::ptr::null_mut()), _pack: core::marker::PhantomData }
    }

    /// Assigns the end of the place.
    pub fn set(&self, free: fn(core::ptr::NonNull<T>)) {
        self.set.store(free as *mut (), core::sync::atomic::Ordering::Release);
    }

    /// The end of the place given now: it stays with the place. `default` - when the application set none.
    #[inline]
    pub fn get(&self, default: fn(core::ptr::NonNull<T>)) -> fn(core::ptr::NonNull<T>) {
        let p = self.set.load(core::sync::atomic::Ordering::Acquire);
        if p.is_null() {
            return default;
        }
        // SAFETY: only `set` stores here, a function of this type
        unsafe { core::mem::transmute::<*mut (), fn(core::ptr::NonNull<T>)>(p) }
    }
}

/// The default of `new_P` and `free_P` ( as C `adhoc·connection·receiver·Arena` ): the places of the packs, the `N` static ones
/// first - in the arena itself, in `.bss` of `_Allocator::DEFAULT`, made at their first use ( zero memory is not a pack ). A place
/// that ended serves the next pack with its memory; the static ones all out - a place of the heap, it goes back to the heap at its
/// end: the list never grows. [`Arena::spilled`] counts them: how many static places a connection wants. A receive sets every field
/// of a pack, a null one too.
/// The section of the free list is a few words, it never waits on the heap: one core of a microcontroller ( Cortex-M ) - the
/// interrupts masked, an interrupt may take or give a place and a spin there would wait forever for the code it interrupted; else
/// the lock. An arena of a thread, of a batch, needs none - assign one of your own.
pub struct Arena<T, const N: usize> {
    free: crate::lib::adhoc::sys::Mutex<Places>,
    ended: core::cell::UnsafeCell<[*mut u8; N]>,
    places: core::cell::UnsafeCell<[core::mem::MaybeUninit<T>; N]>,
}

/// The counts of an [`Arena`], all zero when empty - the static of the arenas is in `.bss`, no copy of it in the flash of a
/// microcontroller. Not generic: one copy of its code serves the arenas of all packs. An arena keeps the static places that
/// ended in its array `ended` ( `kept` of them ).
pub(crate) struct Places {
    kept: usize,
    fresh: usize,
    spilled: usize,
}

impl Places {
    /// None kept: all zero.
    pub(crate) const EMPTY: Places = Places { kept: 0, fresh: 0, spilled: 0 };
}

// SAFETY: the places are owned by the arena until given out; `ended` and the making of a static place go under its section
unsafe impl<T: Send, const N: usize> Send for Arena<T, N> {}
unsafe impl<T: Send, const N: usize> Sync for Arena<T, N> {}

impl<T, const N: usize> Arena<T, N> {
    pub const fn new() -> Self {
        Self {
            free: crate::lib::adhoc::sys::Mutex::new(Places::EMPTY),
            ended: core::cell::UnsafeCell::new([core::ptr::null_mut(); N]),
            places: core::cell::UnsafeCell::new([const { core::mem::MaybeUninit::uninit() }; N]),
        }
    }

    /// A static place serves the next pack; one of the heap goes back to it.
    #[inline]
    pub fn give(&self, pack: core::ptr::NonNull<T>) {
        let at = (pack.as_ptr() as usize).wrapping_sub(self.places.get() as usize);
        if core::mem::size_of::<[T; N]>() <= at {
            return unleak(pack); // of the heap
        }
        arena_give(&self.free, self.ended.get().cast(), N, pack.cast())
    }

    /// How many places came from the heap: the static ones were all out.
    pub fn spilled(&self) -> usize {
        let held = irq_off();
        let n = self.free.lock().spilled;
        irq_on(held);
        n
    }
}

impl<T: Default, const N: usize> Arena<T, N> {
    /// A place that ended - the last one, its memory is the warmest -, a static one, or one of the heap.
    #[inline]
    pub fn take(&self) -> core::ptr::NonNull<T> {
        match arena_take(&self.free, self.ended.get().cast(), N) {
            Take::Place(p) => p.cast(),
            Take::Fresh(i) => {
                // SAFETY: `i < N`, the section gave this index once: nobody else holds the place
                let p = unsafe { (*self.places.get()).as_mut_ptr().add(i) }.cast::<T>();
                unsafe {
                    p.write(T::default());
                    core::ptr::NonNull::new_unchecked(p)
                }
            }
            Take::Spill => leak(Box::default()),
        }
    }
}

/// What the section of an arena gives: a place that ended, the index of a static place not made yet, or none - the heap.
pub(crate) enum Take {
    Place(core::ptr::NonNull<u8>),
    Fresh(usize),
    Spill,
}

/// The section of an arena on one core of a microcontroller: the interrupts masked ( PRIMASK ), the mask before given back - a
/// section inside a section keeps them masked. The lock inside it then never waits.
#[cfg(all(target_os = "none", target_arch = "arm"))]
#[inline(always)]
fn irq_off() -> u32 {
    let mask: u32;
    // SAFETY: reads and sets the mask of the interrupts of this core only
    unsafe { core::arch::asm!("mrs {0}, primask", "cpsid i", out(reg) mask, options(nostack, preserves_flags)) };
    mask
}

#[cfg(all(target_os = "none", target_arch = "arm"))]
#[inline(always)]
fn irq_on(mask: u32) {
    // SAFETY: puts back the mask `irq_off` read
    unsafe { core::arch::asm!("msr primask, {0}", in(reg) mask, options(nostack, preserves_flags)) };
}

#[cfg(not(all(target_os = "none", target_arch = "arm")))]
#[inline(always)]
fn irq_off() -> u32 {
    0
}

#[cfg(not(all(target_os = "none", target_arch = "arm")))]
#[inline(always)]
fn irq_on(_: u32) {}

/// [`Arena::take`] under the section: one copy for the arenas of all packs where there is no OS.
#[cfg_attr(target_os = "none", inline(never))]
#[cfg_attr(not(target_os = "none"), inline(always))]
pub(crate) fn arena_take(free: &crate::lib::adhoc::sys::Mutex<Places>, ended: *mut *mut u8, n: usize) -> Take {
    let held = irq_off();
    let mut g = free.lock();
    let take = if g.kept != 0 {
        g.kept -= 1;
        // SAFETY: `kept < n`, `arena_give` wrote a place there
        Take::Place(unsafe { core::ptr::NonNull::new_unchecked(ended.add(g.kept).read()) })
    } else if g.fresh < n {
        g.fresh += 1;
        Take::Fresh(g.fresh - 1)
    } else {
        g.spilled += 1;
        Take::Spill
    };
    drop(g);
    irq_on(held);
    take
}

/// [`Arena::give`] of a static place under the section.
#[cfg_attr(target_os = "none", inline(never))]
#[cfg_attr(not(target_os = "none"), inline(always))]
pub(crate) fn arena_give(free: &crate::lib::adhoc::sys::Mutex<Places>, ended: *mut *mut u8, n: usize, place: core::ptr::NonNull<u8>) {
    let held = irq_off();
    let mut g = free.lock();
    assert!(g.kept < n, "the arena of a pack: more places end than the static ones");
    // SAFETY: `kept < n`: in the array
    unsafe { ended.add(g.kept).write(place.as_ptr()) };
    g.kept += 1;
    drop(g);
    irq_on(held);
}

/// Where a pack being received goes: the place the application gives once the pack is to be read, or, when nobody is to
/// get it, a place of the library - the application is not asked. What is still here when the receive of the pack ends is
/// dropped.
pub enum Slot<T> {
    Empty,
    Held(Ref<T>),
    Skip(Ref<T>),
}

impl<T> Default for Slot<T> {
    #[inline(always)]
    fn default() -> Self {
        Slot::Empty
    }
}

impl<T: Default> Slot<T> {
    /// The place the bytes of the pack go to: made at the first call - by `make`, or, nobody is to get the pack, by `skip` ( the
    /// arena of `_Allocator::DEFAULT` ).
    #[inline]
    pub fn dst(&mut self, dropping: bool, make: impl FnOnce() -> Ref<T>, skip: impl FnOnce() -> Ref<T>) -> &mut T {
        if let Slot::Empty = self {
            *self = if dropping { Slot::Skip(skip()) } else { Slot::Held(make()) };
        }
        match self {
            Slot::Held(r) => &mut **r,
            Slot::Skip(b) => &mut **b,
            Slot::Empty => unreachable!(),
        }
    }
}

impl<T> Slot<T> {
    /// The pack received, unless it was taken.
    #[inline]
    pub fn get_mut(&mut self) -> Option<&mut T> {
        match self {
            Slot::Held(r) => Some(&mut **r),
            _ => None,
        }
    }

    /// The pack is the application's from now on.
    #[inline]
    pub fn take(&mut self) -> Option<Ref<T>> {
        match core::mem::take(self) {
            Slot::Held(r) => Some(r),
            _ => None,
        }
    }
}

/// Incrementally decodes a packet from [`Rx`]. Returns `true` when complete or `false` when input
/// runs out; saved state continues with the next window.
pub trait BytesDst {
    fn put_bytes(&mut self, src: &mut Rx<'_>) -> bool;
}

/// A pack in the heap: a field of a pack in a cycle (`A` in `B`, `B` in `A`) - Rust has no type of
/// infinite size.
impl<T: BytesDst + ?Sized> BytesDst for Box<T> {
    #[inline(always)]
    fn put_bytes(&mut self, src: &mut Rx<'_>) -> bool {
        (**self).put_bytes(src)
    }
}

/// What the application hears of the packs a receiver receives: `P` - the packs of the connection.
/// Set on the generated receiver (its `handler`); the receiving thread calls it.
pub trait EventsHandler<P: ?Sized>: Send + Sync {
    /// The id of a pack is read, the pack is to be received. A [`BytesCopy`] set in
    /// `src.bytes_copy` now gets the bytes of its body.
    fn on_receiving(&self, _src: &mut Rx<'_>, _pack: &P) {}
    /// The pack is received whole.
    fn on_received(&self, _st: &mut RxState, _pack: &P) {}
}

/// The bytes of the pack being received as the receiver takes them: to send them on as they came,
/// to log them. Set in `RxState::bytes_copy` for one pack ([`EventsHandler::on_receiving`]); it
/// gets the body, behind the pack id and the headers of the connection - the id is the pack's.
/// Taken away when the pack is whole or dropped.
pub trait BytesCopy: Send + Sync {
    /// The bytes of the pack this window held - more follow in the next one.
    fn pass(&self, bytes: &[u8]);
    /// The last bytes of the pack: it is whole.
    fn last(&self, bytes: &[u8]);
    /// The pack was dropped before it was whole, or its body never began: what was copied of it is
    /// void.
    fn fail(&self);
}

/// The generated receiver of a connection: where a pack goes once its id is read, and what is done
/// with it once whole.
pub trait RxHost {
    /// The slots of the receive, values in its [`Receiver`]: a level of nesting of the packs each - [`RxCores`] when none of
    /// them has a collection field, else [`RxWhole`]. Past them the receive takes slots of its own.
    type RxSlots: crate::lib::adhoc::connection::levels::Lend<RxSlot> + Default + Send;
    /// The id of a pack is read (`_OnReceiving`): the host prepares the pack it goes into. `false`
    /// - no such pack.
    fn on_receiving(&mut self, src: &mut Rx<'_>, id: u32) -> bool;
    /// Continues the pack being received; its state is in the slots of `src`.
    fn put_bytes(&mut self, src: &mut Rx<'_>) -> bool;
    /// The pack is received whole and verified (`_OnReceived`).
    fn on_received(&mut self, st: &mut RxState);
    /// The pack is received whole and is not dispatched (`drop_received`): in place of
    /// [`on_received`](Self::on_received). Default: nothing.
    #[inline(always)]
    fn on_dropped(&mut self, _st: &mut RxState) {}
    /// What the transport handed over is parsed: a host that counts guaranteed packs reports its
    /// position here, once a receive call.
    fn on_window(&mut self, _st: &mut RxState) {}
    /// The pack in flight is dropped - a framing error, or the stream jumped: what the host fed
    /// with it ends too - a relayed frame (`Relay::inbound_lost`), a frame of a tunnel
    /// (`In::abandon`).
    fn on_abandon(&mut self) {}
    /// The stream goes on past bytes this receiver never got - the peer's journal does not reach
    /// its position: after `on_abandon`, the session hears it.
    fn on_lost(&mut self) {}
    /// The journal of the peer this receiver counts its guaranteed packs in ( `[Resumable]`, `[UDP]` ): what it does with
    /// its position, as the generated host of such a connection gives it ( `position::journal` ). A constant of the host:
    /// the core calls its operations directly. Default: none - a receiver with no journal has none of their code.
    #[inline(always)]
    fn journal() -> Option<Journal<Self>>
    where
        Self: Sized,
    {
        None
    }
    /// The pack `id` is one of the packs the two sides agree by
    /// ([`crate::lib::adhoc::connection::control`]): on a new socket the receiver reads these only,
    /// before the guaranteed pack in progress goes on. Default: none is.
    fn service(&self, _id: u32) -> bool {
        false
    }
    /// The pack `id` is a frame of a tunnel with a Noise of its own ( `[Noise]` of its
    /// description ): it may come in a record in the clear of the Noise of the socket. Default: none
    /// is.
    #[inline(always)]
    fn clear(&self, _id: u32) -> bool {
        false
    }
    /// The pack of the agreement just received whole goes to the control
    /// ([`crate::lib::adhoc::connection::control::Control::heard`]): what it means to the receiver.
    /// Default: nothing.
    fn on_service(&mut self) -> Heard {
        Heard::Nothing
    }
    /// What failed in the session - a guaranteed pack dropped half-way -, to the handler of its
    /// transport. Default: to the handler of the errors of the receive ([`on_error`]).
    fn failure(&self, e: &(dyn core::error::Error + 'static)) {
        crate::lib::adhoc::connection::receiver::on_error::rx_at(crate::lib::adhoc::connection::receiver::on_error::RxOnError::Error, &"the session", &"failed", Some(e))
    }
    /// Where the speed the receiver takes bytes at is kept, bytes a second ([`Receiver`] measures
    /// it once a receive call): a field of the generated connection, a word - an atomic of 64 bits is not on every target.
    /// Default: none, not measured.
    fn speed(&self) -> Option<&core::sync::atomic::AtomicIsize> {
        None
    }
    /// The stages of the chain `id` this host runs receiving by this connection.
    fn chain(_id: u32) -> &'static [Stage]
    where
        Self: Sized,
    {
        &[]
    }
}

/// What a receiver does with the journal of the peer ( [`RxHost::journal`] ): the operations of the position of the receiver,
/// made by the code of the journal ( `position::journal` ). The core names none of them: a receiver with no journal has none
/// of their code, one with it calls them directly - the table is a constant of its host.
pub struct Journal<H: RxHost> {
    /// A receiver made for a new socket of the session: the parse of the guaranteed pack the lost socket cut goes on in it,
    /// the packs of the agreement first.
    pub(crate) go_on: fn(&mut Receiver<H>),
    /// The packs of the agreement on a new socket, ahead of the guaranteed pack in progress: how many bytes of `src` they
    /// took. `None` - the stream is not the one agreed on.
    pub(crate) greet: fn(&mut Receiver<H>, &[u8]) -> Option<usize>,
    /// The socket is gone and the session parks: the guaranteed pack in progress goes to it with the host and the parse.
    pub(crate) suspend: fn(&mut Receiver<H>),
    /// The pack in flight is dropped: the position stays at its start.
    pub(crate) drop_pack: fn(&H),
    /// The peer's stream goes on from this position of its journal.
    pub(crate) moved: fn(&H, i64),
    /// A guaranteed pack is in progress.
    pub(crate) in_pack: fn(&H) -> bool,
    /// The position in the peer's journal, the bytes of the guaranteed pack in progress up to `consumed` counted.
    pub(crate) received_at: fn(&H, i64) -> i64,
}

impl<H: RxHost> Clone for Journal<H> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: RxHost> Copy for Journal<H> {}

macro_rules! slot_index {
    ($index:ident, $index_max:ident, $nulls:ident, $index_max_:ident, $next_index:ident, $next_index_case:ident, $null_at_index:ident, $nulls_:ident) => {
        #[inline(always)]
        pub fn $index_max_(&mut self, max: i32) -> i32 {
            self.$index = 0;
            self.$index_max = max;
            max
        }

        #[inline(always)]
        pub fn $next_index(&mut self) -> bool {
            self.$index += 1;
            self.$index < self.$index_max
        }

        /// The next index, and on it `next_ok_case` becomes the state.
        #[inline(always)]
        pub fn $next_index_case(&mut self, next_ok_case: u32) -> bool {
            self.$index += 1;
            if self.$index < self.$index_max {
                self.state = next_ok_case;
                return true;
            }
            false
        }

        #[inline(always)]
        pub fn $null_at_index(&self) -> bool {
            self.$nulls & 1 << (self.$index & 7) == 0
        }

        #[inline(always)]
        pub fn $nulls_(&mut self, nulls: u32, index: i32) {
            self.$index = index + trailing8zeros(nulls);
            self.$nulls = nulls;
        }
    };
}

/// Reusable decoding state for one nesting level, including the root packet.
///
/// Frequently accessed field state precedes the map key. `repr(C)` preserves the declared field
/// order. Array storage is resized by the packet decoder before elements are assigned.
#[derive(Debug, Default, Clone)]
#[repr(C)]
pub struct RxSlot {
    pub state: u32,
    pub fields_nulls: i32,

    pub index0: i32,
    pub index_max0: i32,
    pub nulls0: u32,

    pub index1: i32,
    pub index_max1: i32,
    pub nulls1: u32,

    pub index2: i32,
    pub index_max2: i32,
    pub nulls2: u32,

    pub index3: i32,
    pub index_max3: i32,
    pub nulls3: u32,

    pub max_items: i32,
    pub tmp: i32,
    /// The key of a map item received while its value is still on the way: a number or a string
    /// (`_string`).
    pub key: u64,
    /// The high half of an `Int128` / `UInt128` key; the low one is in `key`.
    pub key_: u64,
    pub key_str: String,
}

// The head of the slot is SlotCore ( a core is read as the slot ), its alignment - that of Cores.
const _: () = {
    use crate::lib::adhoc::connection::levels::SlotCore;
    use core::mem::{align_of, offset_of};
    assert!(offset_of!(RxSlot, state) == offset_of!(SlotCore, state) && offset_of!(RxSlot, fields_nulls) == offset_of!(SlotCore, fields_nulls));
    assert!(offset_of!(RxSlot, index0) == offset_of!(SlotCore, index0) && offset_of!(RxSlot, index_max0) == offset_of!(SlotCore, index_max0));
    assert!(align_of::<RxSlot>() <= 8);
};

/// The slots of a receive, values in its [`Receiver`]: `N` whole slots ( a host with collection fields ), that may grow to `M` levels.
pub type RxWhole<const N: usize, const M: usize> = crate::lib::adhoc::connection::levels::Whole<RxSlot, N, M>;
/// The slots of a receive, values in its [`Receiver`]: `N` cores ( a host none of whose packs has a collection field ), that may grow
/// to `M` levels.
pub type RxCores<const N: usize, const M: usize> =
    crate::lib::adhoc::connection::levels::Cores<N, { core::mem::size_of::<RxSlot>() - core::mem::size_of::<crate::lib::adhoc::connection::levels::SlotCore>() }, M>;

impl RxSlot {
    slot_index!(index0, index_max0, nulls0, index_max_0, next_index0, next_index0_case, null_at_index0, nulls_0);
    slot_index!(index1, index_max1, nulls1, index_max_1, next_index1, next_index1_case, null_at_index1, nulls_1);
    slot_index!(index2, index_max2, nulls2, index_max_2, next_index2, next_index2_case, null_at_index2, nulls_2);
    slot_index!(index3, index_max3, nulls3, index_max_3, next_index3, next_index3_case, null_at_index3, nulls_3);
}

/// The trailing zero bits of the low byte of `i`, 8 for 0 (`trailing8Zeros`).
#[inline(always)]
pub fn trailing8zeros(i: u32) -> i32 {
    ((i & 0xFF) | 0x100).trailing_zeros() as i32
}

/// What a receiver keeps from window to window.
pub struct RxState {
    pub mode: u8,
    pub u4: u32,
    pub u8: u64,
    pub u8_: u64,
    pub bytes_left: i32,
    pub bytes_max: i32,
    pub bits: u32,
    pub bit: i32,
    /// The pack being received is not to be dispatched when it ends (`drop_received`).
    pub drop_received: bool,
    /// What stopped the stream; set, the receiver parses nothing more until [`RxState::close`].
    pub error: Option<RxError>,
    /// The bytes of the pack id (1..=4).
    pub id_bytes: i32,
    /// The received string, taken by the pack with [`RxState::get_string`].
    str: Option<String>,
    /// A string cut by the end of a window and all ASCII so far: its bytes.
    bys: Vec<u8>,
    /// The memory of a string a field gave up ([`RxState::get_string_into`]): the next string
    /// received is made in it.
    spare: Vec<u8>,
    /// The memory of the strings collections gave up ([`RxState::give_string`]): the keys of a `Set` / `Map` received
    /// again give their memory to the keys that replace them. Of one pack only: what it did not take goes when it ends -
    /// a connection keeps nothing between packs.
    spares: Vec<Vec<u8>>,
    /// A string cut by the end of a window that met a character above 0x7F: its UTF-16 units. A
    /// high surrogate waiting for its low one: the pair is one character.
    hi: u16,
    wide: bool,
    /// A value the window cut goes on here: the code that parked it sets it ( `retry_get4` / `8` / `16`, the signed ones, lengths,
    /// varints, strings ), [`Rx::resume`] calls it and names no kind of value - a host with no field of a kind links none of its
    /// code. 1 - whole, 0 - the window ended, -1 - the error of the state is set.
    pub(crate) resume_cut: fn(&mut Rx<'_>) -> i8,
    dims: Vec<i32>,
    /// The slots of the levels ( `levels` ): of the [`Receiver`], or the state's own.
    levels: crate::lib::adhoc::connection::levels::Levels<RxSlot>,
    /// The level the code being run is at.
    level: usize,
    /// The levels a parked pack has open: the driver resumes them all.
    depth: usize,
    /// A pack is being received.
    in_pack: bool,
    /// The bytes being parsed are of a record in the clear ([`Receiver::on_clear`]).
    clear: bool,
    /// The pack being received - its id too - began in a record in the clear: its id is checked
    /// ([`RxHost::clear`]); it goes on so, or sealed - a replay.
    pack_clear: bool,
    /// The stages of the chains of the connection by their numbers ([`RxHost::chain`]).
    stages: fn(u32) -> &'static [Stage],
    /// The streams of chains in flight, the file field the window cut and the hook armed for the next stream ( `chunked::RxStreams` ):
    /// made by the first of them.
    streams: Option<Box<dyn Streams>>,
    /// The bytes of the stream taken before the current window.
    consumed: i64,
    /// The keys of the session: the ChaCha20 stage of a pack chain finds the key a pack names. None - a session with no keys:
    /// nothing is made for it.
    pub keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>,
    /// The keys of the Envelope stages of the connection ( [`crate::lib::chain::Envelope`] ): what the packs it takes are opened and checked with.
    pub envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>,
    /// Receive buffer backing the current window, or a null pointer for independent byte slices. A
    /// relay may transfer its allocation through [`Rx::take_storage`].
    owner: usize,
    /// The pack being received is kept as its bytes as well: its id and what of its body came so
    /// far ( a `Capture`, erased: 0 - none ). Its end and its growth are named only through `capture_end` / `capture_keep`, set
    /// where a capture begins ( [`Rx::capture`] ) - a host that never captures links no code of captures.
    capture: usize,
    capture_end: fn(usize),
    capture_keep: fn(usize, &[u8]),
    /// Where the bytes kept begin in the window being parsed.
    capture_from: usize,
    /// Gets the bytes of the pack being received: set for one pack, in
    /// [`EventsHandler::on_receiving`]; taken away when the pack is whole ([`BytesCopy::last`]) or
    /// dropped ([`BytesCopy::fail`]).
    pub bytes_copy: Option<alloc::sync::Arc<dyn BytesCopy>>,
    /// Where the bytes of the copy begin in the window being parsed; negative - not yet: the
    /// headers of the connection go first.
    copy_from: isize,
    /// The parse of the packs of the agreement on a new socket ( `position::greet` ): the packs of the agreement go to the
    /// host, any other is refused - the stream is not the one agreed on; the answer to the position named stops the parse
    /// right behind it. The same parse of the host type as the packs of the connection: no host type of its own, no second
    /// copy of the parse in the code. Only a host with a journal ( [`RxHost::journal`] ) reads it.
    pub(crate) greeting: bool,
    /// What the packs of the agreement parsed here mean to the receiver ( `greeting` ).
    pub(crate) heard: Heard,
}

/// A pack the copy follows dropped with the receiver: the copy hears it. The streams in flight go after it, with `streams`: their
/// hooks hear they were torn.
impl Drop for RxState {
    fn drop(&mut self) {
        self.drop_capture();
        if let Some(c) = self.bytes_copy.take() {
            c.fail();
        }
    }
}

/// Where an error of a receive happened, for its handler: a receive, and the pack in flight in it.
impl core::fmt::Display for RxState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("a receive")?;
        if self.in_pack {
            write!(f, ", the pack in flight:
{self:?}")?;
        }
        Ok(())
    }
}

/// The pack in flight, level by level: a line a level, indented by its depth, with the state of its
/// slot - `<` marks the level being parsed; then the mode and what a value the window cut has left
/// to read. Empty between packs.
impl core::fmt::Debug for RxState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if !self.in_pack {
            return Ok(());
        }
        for i in 0..self.depth.min(self.levels.len()) {
            writeln!(f, "{:\t<i$}level {i}\t{}{}", "", self.levels.state(i), if i == self.level { " <" } else { "" })?;
        }
        write!(f, "mode {} bytes_left {} of {}", self.mode, self.bytes_left, self.bytes_max)?;
        match &self.error {
            Some(e) => write!(f, " error {e:?}"),
            None => Ok(()),
        }
    }
}

impl RxState {
    /// The memory of the strings collections gave up and the pack did not take: freed when the pack ends.
    #[inline]
    pub(super) fn drop_spares(&mut self) {
        if !self.spares.is_empty() {
            self.spares = Vec::new();
        }
    }

    /// A state of its own: with no keys.
    pub fn new(id_bytes: i32) -> Self {
        Self::keyed(id_bytes, None)
    }

    /// A state of a [`Receiver`]: its slots are of the receiver ( [`lend`](Self::lend) ).
    pub(crate) fn lent(id_bytes: i32) -> Self {
        let mut s = core::mem::MaybeUninit::uninit();
        Self::keyed_at(&mut s, id_bytes, None, false);
        // SAFETY: written whole
        unsafe { s.assume_init() }
    }

    /// A state with the keys of the session ( [`RxState::keys`] ): a receiver of a connection has them from the start - no keys
    /// made to be replaced.
    pub fn keyed(id_bytes: i32, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>) -> Self {
        let mut s = core::mem::MaybeUninit::uninit();
        Self::keyed_at(&mut s, id_bytes, keys, true);
        // SAFETY: written whole
        unsafe { s.assume_init() }
    }

    /// [`keyed`](Self::keyed) on the heap, made in its place.
    pub fn boxed(id_bytes: i32, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>) -> Box<Self> {
        let mut b = Box::new_uninit();
        Self::keyed_at(&mut b, id_bytes, keys, true);
        // SAFETY: written whole
        unsafe { b.assume_init() }
    }

    /// [`keyed`](Self::keyed) written at `dst`: in the place of the state - no copy of it on the stack.
    /// `own` - a slot of its own; else the slots of its owner ( a [`Receiver`] lends them ).
    pub(crate) fn keyed_at(dst: &mut core::mem::MaybeUninit<Self>, id_bytes: i32, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>, own: bool) {
        dst.write(Self {
            mode: mode::OK,
            u4: 0,
            u8: 0,
            u8_: 0,
            bytes_left: id_bytes,
            bytes_max: id_bytes,
            bits: 0,
            bit: 0,
            drop_received: false,
            error: None,
            id_bytes,
            str: None,
            bys: Vec::new(),
            spare: Vec::new(),
            spares: Vec::new(),
            hi: 0,
            wide: false,
            resume_cut: |_| -1,
            dims: Vec::new(),
            levels: crate::lib::adhoc::connection::levels::Levels::new(own),
            level: 0,
            depth: 1,
            in_pack: false,
            clear: false,
            pack_clear: false,
            stages: chain::no_stages,
            streams: None,
            consumed: 0,
            keys,
            envelope: None,
            owner: 0,
            capture: 0,
            capture_end: |_| {},
            capture_keep: |_, _| {},
            capture_from: 0,
            bytes_copy: None,
            copy_from: 0,
            greeting: false,
            heard: Heard::Nothing,
        });
    }

    /// The state of the parse of the packs of the agreement ( [`greeting`](Self::greeting) ), on the heap: a slot of its own.
    pub(crate) fn greeter(id_bytes: i32, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>) -> Box<Self> {
        let mut st = Self::boxed(id_bytes, keys);
        st.greeting = true;
        st
    }

    /// Between packs: no pack, nor a pack id, is received in part (`idle`). A pack id the window
    /// cut counts - a new frame there tears it, a reseat there would graft the next connection's
    /// bytes onto it.
    #[inline]
    pub fn idle(&self) -> bool {
        !self.in_pack && self.bytes_left == self.id_bytes
    }

    /// Forgets the pack in progress - a pack id read in part too - and waits for a pack id
    /// (`Abandon`).
    pub fn abandon(&mut self) {
        self.in_pack = false;
        self.set_level(0);
        self.depth = 1;
        self.mode = mode::OK;
        self.bytes_left = self.id_bytes;
        self.bytes_max = self.id_bytes;
        self.u4 = 0;
        self.str = None;
        self.drop_spares();
        self.drop_capture();
        if let Some(c) = self.bytes_copy.take() {
            c.fail();
        }
        // the sinks of the streams and the file in flight go now, unflushed: the stream was torn
        if let Some(s) = self.streams.as_mut() {
            s.abandon();
        }
    }

    /// The pack received last, kept as its bytes ([`Rx::capture`]): to be sent on as it came, by
    /// many connections.
    #[inline]
    pub fn take_capture(&mut self) -> Option<crate::lib::adhoc::connection::receiver::bytes_copy::Capture> {
        if self.capture == 0 {
            return None;
        }
        Some(crate::lib::adhoc::connection::receiver::bytes_copy::Capture::unerase(core::mem::take(&mut self.capture)))
    }

    /// The capture goes, not taken: back to its pool.
    #[inline]
    fn drop_capture(&mut self) {
        if self.capture != 0 {
            (self.capture_end)(core::mem::take(&mut self.capture));
        }
    }

    /// The bytes of the window up to `to` go to the pack being captured.
    #[inline]
    fn keep(&mut self, src: &[u8], to: usize) {
        if self.capture != 0 {
            (self.capture_keep)(self.capture, &src[self.capture_from..to]);
        }
    }

    /// Ends the session (`Close`): nothing of it stays, and the error is gone.
    pub fn close(&mut self) {
        self.abandon();
        self.u8_ = 0;
        self.drop_received = false;
        self.error = None;
        self.levels.reset();
    }

    /// The code goes to `level`, to its slot.
    #[inline(always)]
    pub(crate) fn set_level(&mut self, level: usize) {
        self.level = level;
        self.levels.set(level);
    }

    /// A slot for level `l`: past the slots there - the state's own ones, up to the levels the host names. false - deeper: the
    /// error "too deep" is set.
    #[inline(always)]
    pub(crate) fn ensure(&mut self, l: usize) -> bool {
        self.levels.ensure(l, self.level) || self.too_deep(l)
    }

    #[cold]
    #[inline(never)]
    fn too_deep(&mut self, l: usize) -> bool {
        let max = self.levels.max;
        crate::lib::adhoc::connection::receiver::on_error::rx_at(crate::lib::adhoc::connection::receiver::on_error::RxOnError::Overflow, &*self, &format_args!("the nesting of packs is deeper than {max}"), None);
        self.error = Some(RxError::Overflow { got: l as u64 + 1, max: max as u64 });
        false
    }

    /// The slot of level `i`.
    #[inline(always)]
    pub(crate) fn slot_at(&mut self, i: usize) -> &mut crate::lib::adhoc::connection::levels::SlotCore {
        // SAFETY: i < the slots there ( ensure )
        unsafe { &mut *self.levels.at(i) }
    }

    /// The slots of the owner where it is now: each call of a [`Receiver`] into the state begins with it.
    #[inline(always)]
    pub(crate) fn lend(&mut self, slots: crate::lib::adhoc::connection::levels::Lent<RxSlot>) {
        self.levels.lend(slots, self.level);
    }

    /// The state leaves its [`Receiver`] ( a parked pack ): the slots of the receiver, of `S`, become its own.
    pub(crate) fn own<S: Default>(&mut self) {
        self.levels.own::<S>(self.level);
    }

    #[inline(always)]
    pub fn get_bool_(&self) -> bool {
        self.u4 == 1
    }
    #[inline(always)]
    pub fn get_sbyte_(&self) -> i8 {
        self.u4 as i8
    }
    #[inline(always)]
    pub fn get_byte_(&self) -> u8 {
        self.u4 as u8
    }
    #[inline(always)]
    pub fn get_short_(&self) -> i16 {
        self.u4 as i16
    }
    #[inline(always)]
    pub fn get_ushort_(&self) -> u16 {
        self.u4 as u16
    }
    #[inline(always)]
    pub fn get_char_(&self) -> u16 {
        self.u4 as u16
    }
    #[inline(always)]
    pub fn get_int_(&self) -> i32 {
        self.u4 as i32
    }
    #[inline(always)]
    pub fn get_uint_(&self) -> u32 {
        self.u4
    }
    #[inline(always)]
    pub fn get_long_(&self) -> i64 {
        self.u8 as i64
    }
    #[inline(always)]
    pub fn get_ulong_(&self) -> u64 {
        self.u8
    }
    #[inline(always)]
    pub fn get_int128_(&self) -> i128 {
        self.get_uint128_() as i128
    }
    #[inline(always)]
    pub fn get_uint128_(&self) -> u128 {
        (self.u8_ as u128) << 64 | self.u8 as u128
    }
    #[inline(always)]
    pub fn get_float_(&self) -> f32 {
        f32::from_bits(self.u4)
    }
    #[inline(always)]
    pub fn get_double_(&self) -> f64 {
        f64::from_bits(self.u8)
    }
    /// The bits `try_get_bits` read.
    #[inline(always)]
    pub fn get_bits_(&self) -> u32 {
        self.u4
    }

    /// The dimension at `index` (`dim(int)`).
    #[inline]
    pub fn dim(&self, index: usize) -> i32 {
        self.dims[index]
    }

    /// Decodes ZigZag (`zig_zag`).
    #[inline(always)]
    pub fn zig_zag(src: u64) -> i64 {
        (-((src & 1) as i64)) ^ ((src >> 1) as i64)
    }

    /// `Receiver.Write`: parses `src` as far as it goes. Returns the bytes taken and whether a pack
    /// ended right there - then the caller dispatches it (or the framing checks its CRC first) and
    /// calls again with the rest. Negative - the stream is broken: [`RxState::error`] says why.
    pub fn write<H: RxHost>(&mut self, src: &[u8], host: &mut H) -> (isize, bool) {
        if self.error.is_some() {
            return (-1, false);
        }
        match crate::lib::adhoc::sys::catch_unwind(|| self.write_in(src, host)) {
            Ok(r) => r,
            Err(_) => {
                // a pack body panicked: every byte offset after it is untrustworthy - the pack in
                // flight is dropped and the stream broken, as by a parse error; the default hook
                // printed the panic already
                self.abandon();
                self.error = Some(RxError::Broken("a pack body panicked"));
                (-1, false)
            }
        }
    }

    fn write_in<H: RxHost>(&mut self, src: &[u8], host: &mut H) -> (isize, bool) {
        if self.idle() {
            self.pack_clear = self.clear;
        } else if self.clear && !self.pack_clear {
            // a pack begun sealed goes on in the clear: spliced. The other way is a replay of the journal, sealed, from the
            // middle of a frame the peer had in the clear
            self.error.get_or_insert(RxError::Broken("a pack begun sealed goes on in a record in the clear"));
            self.abandon();
            return (-1, false);
        }
        // the packs of the agreement ( a host with a journal only: with none the test is gone in the build ) - no chain
        let greeting = H::journal().is_some() && self.greeting;
        self.stages = if greeting { chain::no_stages } else { H::chain };
        self.capture_from = 0;
        if 0 <= self.copy_from {
            self.copy_from = 0;
        }
        let mut rx = Rx { buffer: src, byte_: 0, byte_max: src.len(), st: self };
        while rx.byte_ < rx.byte_max {
            if !rx.st.in_pack {
                rx.st.drop_capture(); // the pack before was captured and not taken
                if rx.not_get4() {
                    break; // the id goes on in the next window
                }
                let id = rx.st.u4;
                rx.st.u4 = 0;
                rx.st.drop_received = false;
                rx.st.level = 0;
                rx.st.levels.start();
                rx.st.slot_at(0).state = 0;
                rx.st.u8_ = 0;
                rx.st.depth = 1;
                rx.st.copy_from = rx.byte_ as isize; // the id is read: the copy starts here, unless the host defers it
                if rx.st.pack_clear && (greeting || !host.clear(id)) {
                    // only frames of tunnels with a Noise of their own go in the clear: anything else there is forged
                    rx.st.error.get_or_insert(RxError::Broken("a record in the clear carries what is not a frame of a tunnel with a Noise of its own"));
                    rx.st.abandon();
                    return (-1, false);
                }
                // on a new socket the packs of the agreement only
                if !((!greeting || host.service(id)) && host.on_receiving(&mut rx, id)) {
                    rx.st.error.get_or_insert(RxError::InvalidId(id));
                    rx.st.abandon();
                    return (-1, false);
                }
                rx.st.in_pack = true;
            } else {
                match rx.resume() {
                    1 => {}
                    0 => break,
                    _ => return (-1, false),
                }
            }
            rx.st.mode = mode::OK;
            rx.st.set_level(0);
            if !host.put_bytes(&mut rx) {
                if rx.st.error.is_some() {
                    return (-1, false);
                }
                break;
            }
            if rx.st.error.is_some() {
                return (-1, false); // whole, but a value out of its limits broke it: not delivered
            }
            // the pack is whole
            rx.st.drop_spares();
            rx.st.keep(rx.buffer, rx.byte_);
            if let Some(c) = rx.st.bytes_copy.take() {
                match usize::try_from(rx.st.copy_from) {
                    Ok(from) => c.last(&rx.buffer[from..rx.byte_]),
                    Err(_) => c.fail(), // its body never began
                }
            }
            rx.st.in_pack = false;
            rx.st.depth = 1;
            rx.st.u4 = 0;
            rx.st.bytes_left = rx.st.id_bytes;
            rx.st.bytes_max = rx.st.id_bytes;
            rx.st.consumed += rx.byte_ as i64;
            return (rx.byte_ as isize, true);
        }
        let n = rx.byte_ as isize;
        if rx.st.error.is_some() {
            return (-1, false);
        }
        rx.st.keep(rx.buffer, rx.byte_);
        if let (Some(c), Ok(from)) = (&rx.st.bytes_copy, usize::try_from(rx.st.copy_from)) {
            c.pass(&rx.buffer[from..rx.byte_]);
        }
        rx.st.consumed += n as i64;
        (n, false)
    }

    /// The bytes of the stream taken so far: the place of a pack in it. Behind the pack once it is
    /// whole.
    #[inline]
    pub fn consumed(&self) -> i64 {
        self.consumed
    }

    /// [`write_all_until`](Self::write_all_until) over `[at, end)` of the receive buffer of the
    /// connection. A relay may take its storage over ([`Rx::take_storage`]).
    pub fn write_all_block<H: RxHost>(&mut self, block: &crate::lib::adhoc::buf::RxBuf, at: usize, end: usize, host: &mut H, stop: Option<&core::sync::atomic::AtomicBool>) -> isize {
        // SAFETY: `[at, end)` are the connection's plain bytes; nobody writes them while they are
        // parsed
        let src = unsafe { block.slice(at, end) };
        self.owner = block as *const crate::lib::adhoc::buf::RxBuf as usize;
        let n = self.write_all_until(src, host, stop);
        self.owner = 0;
        n
    }

    /// Parses `src` to its end without framing, dispatching each pack the moment it is whole.
    /// Negative - broken.
    #[inline]
    pub fn write_all<H: RxHost>(&mut self, src: &[u8], host: &mut H) -> isize {
        self.write_all_until(src, host, None)
    }

    /// As [`write_all`](Self::write_all), and `stop` set by the handler of a pack stops it right
    /// behind that pack: the rest is left to the caller (the session moved, its receiver takes the
    /// rest - [`crate::lib::network::reseat`]).
    pub fn write_all_until<H: RxHost>(&mut self, mut src: &[u8], host: &mut H, stop: Option<&core::sync::atomic::AtomicBool>) -> isize {
        let all = src.len();
        loop {
            let (n, done) = self.write(src, host);
            if n < 0 {
                if let Some(e) = &self.error {
                    e.report(self);
                }
                return n;
            }
            let greeting = H::journal().is_some() && self.greeting; // with no journal: gone in the build
            if done {
                if greeting {
                    if greeted(self, host) {
                        return (all - (src.len() - n as usize)) as isize; // the answer to the position named: the pack in progress follows
                    }
                } else {
                    dispatch(self, host);
                }
                // a plain load a pack: the flag is up only after a move, the swap that takes it down
                // only then
                if stop.is_some_and(|s| s.load(core::sync::atomic::Ordering::Relaxed) && s.swap(false, core::sync::atomic::Ordering::AcqRel)) {
                    src = &src[n as usize..];
                    host.on_window(self);
                    return (all - src.len()) as isize; // the session moved: the rest goes to its receiver
                }
            }
            src = &src[n as usize..];
            if src.is_empty() || !done {
                if !greeting {
                    host.on_window(self);
                }
                return (all - src.len()) as isize; // a pack that waits (a relay) leaves the rest to the transport
            }
        }
    }
}

/// The pack is whole: to the host - received, or dropped (`drop_received`). Where there is no OS a call of its own: what the
/// host does with a pack ( the actors, their handlers ) is not in the frame of the parse, the deepest stack of a receive is the
/// less by it.
#[cfg_attr(target_os = "none", inline(never))]
#[cfg_attr(not(target_os = "none"), inline(always))]
fn dispatch<H: RxHost>(st: &mut RxState, host: &mut H) {
    if st.drop_received {
        st.drop_received = false;
        host.on_dropped(st);
    } else {
        host.on_received(st);
    }
}

/// A pack of the agreement is whole ( [`RxState::greeting`] ): to the control - what it means to the receiver; a dropped one -
/// to nobody. `true` - the answer to the position named: the parse stops right behind it.
#[cold]
#[inline(never)]
fn greeted<H: RxHost>(st: &mut RxState, host: &mut H) -> bool {
    if st.drop_received {
        st.drop_received = false;
        return false;
    }
    let h = host.on_service();
    if h == Heard::Nothing {
        return false;
    }
    st.heard = h;
    true
}

/// A receiver over one window of bytes.
pub struct Rx<'a> {
    pub buffer: &'a [u8],
    pub byte_: usize,
    pub byte_max: usize,
    st: &'a mut RxState,
}

impl Deref for Rx<'_> {
    type Target = RxState;
    #[inline(always)]
    fn deref(&self) -> &RxState {
        self.st
    }
}

impl DerefMut for Rx<'_> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut RxState {
        self.st
    }
}

impl<'a> Rx<'a> {
    /// The pack whose id was just read is kept as its bytes as well, in the region `OnReceiving`:
    /// received whole, it is taken by [`RxState::take_capture`] and sent on as it came - by many
    /// connections ([`crate::lib::adhoc::connection::transmitter::broadcaster::Broadcaster`]).
    pub fn capture(&mut self, id: u32) {
        use crate::lib::adhoc::connection::receiver::bytes_copy::Capture;
        self.st.drop_capture(); // the pack before, captured and not taken, goes back to the pool
        self.st.capture = Capture::start(id).erase();
        self.st.capture_end = Capture::end;
        self.st.capture_keep = Capture::keep_bytes;
        self.st.capture_from = self.byte_;
    }

    /// The body of a pack captured begins here: what was kept of it before - the headers of the
    /// connection - is dropped. The copy of [`RxState::bytes_copy`] begins here too.
    #[inline]
    pub fn capture_body(&mut self) {
        if self.st.capture != 0 {
            crate::lib::adhoc::connection::receiver::bytes_copy::Capture::body_of(self.st.capture).clear();
            self.st.capture_from = self.byte_;
        }
        self.st.copy_from = self.byte_ as isize;
    }

    /// The copy of the pack whose id was just read waits for its body: the headers of the
    /// connection go first, it begins at [`capture_body`](Self::capture_body).
    #[inline]
    pub fn defer_copy(&mut self) {
        self.st.copy_from = -1;
    }

    /// A receiver of `st` over one `buffer`; a pack from pieces one after another - [`Virtual`].
    pub fn new(buffer: &'a [u8], st: &'a mut RxState) -> Self {
        let n = buffer.len();
        Self { buffer, byte_: 0, byte_max: n, st }
    }

    #[inline(always)]
    pub fn remaining(&self) -> usize {
        self.byte_max - self.byte_
    }

    /// `dst` from its start, on the level the code is at: true - it is received whole in this
    /// window.
    #[inline]
    pub fn get_bytes_dst<D: BytesDst + ?Sized>(&mut self, dst: &mut D) -> bool {
        self.slot().state = 0;
        dst.put_bytes(self)
    }

    /// The window lies in the receive buffer of the connection and runs to the end of the bytes
    /// received: a relay may take the storage over whole.
    #[inline(always)]
    pub fn can_take(&self) -> bool {
        // SAFETY: set by `write_all_block` for the length of the parse
        self.st.owner != 0 && unsafe { &*(self.st.owner as *const crate::lib::adhoc::buf::RxBuf) }.ends_at(self.buffer.as_ptr().wrapping_add(self.byte_max))
    }

    /// The length of the receive buffer the window lies in ([`can_take`](Self::can_take)).
    #[inline(always)]
    pub fn storage_len(&self) -> usize {
        // SAFETY: as in `can_take`
        unsafe { &*(self.st.owner as *const crate::lib::adhoc::buf::RxBuf) }.len()
    }

    /// Takes the receive buffer over ([`can_take`](Self::can_take)): `with`, of its length, goes in
    /// its place and the storage the window lies in comes out - its bytes stay where they are, the
    /// window's slice stays valid. The connection reads on into `with`.
    #[inline]
    pub fn take_storage(&self, with: crate::lib::adhoc::buf::Buf) -> crate::lib::adhoc::buf::Buf {
        debug_assert!(self.can_take());
        // SAFETY: as in `can_take`
        unsafe { &*(self.st.owner as *const crate::lib::adhoc::buf::RxBuf) }.take(with)
    }

    /// The slot of the level the code being run is at.
    #[inline(always)]
    pub fn slot(&mut self) -> &mut RxSlot {
        // SAFETY: `level` < the slots there - `try_get_bytes` grows them before it goes down a level. A core of a host with no
        // collection field: the generated code touches only the core, the bytes of a whole slot are there ( `RxCores` ).
        unsafe { &mut *self.st.levels.slot.cast::<RxSlot>() }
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

    /// The window ran out: the pack goes on at `the_case` (`retry_at`).
    #[inline(always)]
    pub fn retry_at(&mut self, the_case: u32) {
        self.slot().state = the_case;
        self.st.mode = mode::RETRY;
    }

    #[inline(always)]
    pub fn has_bytes(&mut self, next_case: u32) -> bool {
        if self.byte_ < self.byte_max {
            return true;
        }
        self.retry_at(next_case);
        false
    }

    /// Completes the value the previous window parked (`mode`): 1 - done, 0 - this window ran out
    /// too, -1 - broken (the error is set). Nothing parked - on; else the slot the parking code set ( `resume_cut` ).
    pub(crate) fn resume(&mut self) -> i8 {
        if self.st.mode < mode::VAL4 {
            return 1;
        }
        let resume = self.st.resume_cut;
        resume(self)
    }

    // the resumes of the values the window cut, one per kind: named only by the code that parks the kind

    fn resume_val4(rx: &mut Rx<'_>) -> i8 {
        !rx.not_get4() as i8
    }

    fn resume_int1(rx: &mut Rx<'_>) -> i8 {
        if rx.not_get4() {
            return 0;
        }
        rx.st.u8 = rx.st.u4 as i8 as u64;
        1
    }

    fn resume_int2(rx: &mut Rx<'_>) -> i8 {
        if rx.not_get4() {
            return 0;
        }
        rx.st.u8 = rx.st.u4 as i16 as u64;
        1
    }

    fn resume_int4(rx: &mut Rx<'_>) -> i8 {
        if rx.not_get4() {
            return 0;
        }
        rx.st.u8 = rx.st.u4 as i32 as u64;
        1
    }

    fn resume_val8(rx: &mut Rx<'_>) -> i8 {
        let r = rx.remaining().min(i32::MAX as usize) as i32; // a window past 2 GB: more than any value needs
        if r < rx.st.bytes_left {
            let shift = (rx.st.bytes_max - rx.st.bytes_left) * 8;
            rx.st.u8 |= rx.get8(r as usize) << shift;
            rx.st.bytes_left -= r;
            return 0;
        }
        let (left, shift) = (rx.st.bytes_left, (rx.st.bytes_max - rx.st.bytes_left) * 8);
        rx.st.u8 |= rx.get8(left as usize) << shift;
        1
    }

    fn resume_val16(rx: &mut Rx<'_>) -> i8 {
        let r = rx.remaining().min(16) as i32;
        let at = 16 - rx.st.bytes_left;
        if r < rx.st.bytes_left {
            rx.get16_at(at, r);
            rx.st.bytes_left -= r;
            return 0;
        }
        let left = rx.st.bytes_left;
        rx.get16_at(at, left);
        1
    }

    /// The length of a collection ( `mode::LEN0` / `1` / `2` - which of its dimensions ).
    fn resume_len(rx: &mut Rx<'_>) -> i8 {
        if rx.not_get4() {
            return 0;
        }
        let len = rx.st.u4 as i32;
        let level = rx.st.depth - 1;
        // SAFETY: a slot of a host with collection fields, a whole one
        let s = unsafe { &mut *rx.st.levels.at(level).cast::<RxSlot>() };
        let ok = match rx.st.mode {
            mode::LEN0 => s.check_len0(len),
            mode::LEN1 => s.check_len1(len),
            _ => s.check_len2(len),
        };
        if let Err(e) = ok {
            rx.st.error = Some(e);
            return -1;
        }
        1
    }

    fn resume_varint(rx: &mut Rx<'_>) -> i8 {
        rx.varint() as i8
    }

    // nested

    /// A nested pack of at most `max` bytes is taken in place, with no level of its own: no nested
    /// pack of this level is cut by the window ( [`try_get_bytes`](Self::try_get_bytes) resumes that
    /// one ) and the window holds `max` bytes.
    #[inline(always)]
    pub fn fits(&self, max: usize) -> bool {
        self.st.depth <= self.st.level + 1 && max <= self.byte_max - self.byte_
    }

    /// A pack nested in the one being received (`try_get_bytes`): goes one level down and receives
    /// it there. `this_case` - the case of the pack that calls it: a parked nested pack is resumed
    /// from it.
    pub fn try_get_bytes<D: BytesDst + ?Sized>(&mut self, dst: &mut D, this_case: u32) -> bool {
        if self.st.depth <= self.st.level + 1 && !self.st.ensure(self.st.level + 1) {
            return false;
        }
        let parent = self.down();
        let done = dst.put_bytes(self);
        self.up(parent, done, this_case)
    }

    /// One level down for a nested pack (`try_get_bytes`): the level it was at. Not generic - on a
    /// machine with no OS one copy serves every pack.
    #[cfg_attr(target_os = "none", inline(never))]
    #[cfg_attr(not(target_os = "none"), inline(always))]
    fn down(&mut self) -> usize {
        let parent = self.st.level;
        let level = parent + 1;
        if self.st.depth <= level {
            // a fresh nested pack ( its slot: try_get_bytes )
            self.st.slot_at(level).state = 0;
            self.st.u8_ = 0;
            self.st.depth = level + 1;
        }
        self.st.level = level;
        self.st.levels.next();
        parent
    }

    /// Back up from a nested pack (`try_get_bytes`): `done` - it is whole; else the pack that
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

    /// The bytes of the stream taken so far, up to where this window is read: what
    /// [`RxState::consumed`] says once the call is over, the window's own part counted already.
    #[inline]
    pub fn consumed(&self) -> i64 {
        self.st.consumed + self.byte_ as i64
    }

    /// The place of the pack that starts in the stream: before its id.
    #[inline]
    pub fn pack_at(&self) -> i64 {
        self.st.consumed + self.byte_ as i64 - self.st.id_bytes as i64
    }

    // chains

    /// The same receiver over another window: a stage of a chain hands its bytes to the stages
    /// nearer the leaf there.
    #[inline]
    pub fn sub<'b>(&'b mut self, buffer: &'b [u8]) -> Rx<'b> {
        Rx { buffer, byte_: 0, byte_max: buffer.len(), st: &mut *self.st }
    }

    // nulls

    /// The byte of the null fields of the current pack (`get_fields_nulls`).
    #[inline]
    pub fn get_fields_nulls(&mut self, this_case: u32) -> bool {
        if self.byte_ < self.byte_max {
            let b = self.take::<1>()[0] as i32;
            self.slot().fields_nulls = b;
            return true;
        }
        self.retry_at(this_case);
        false
    }

    /// The field is null: its bit is not set (`is_null`).
    #[inline(always)]
    pub fn is_null(&mut self, field: i32) -> bool {
        self.slot().fields_nulls & field == 0
    }

    #[inline(always)]
    pub fn byte_nulls_shift(&mut self, shift: u8) -> bool {
        self.st.u4 = self.get_byte() as u32;
        if self.st.u4 == 0 {
            return false;
        }
        self.st.u8_ |= (self.st.u4 as u64) << shift;
        self.st.u8 = self.st.u8_;
        true
    }

    #[inline(always)]
    pub fn byte_nulls_value(&mut self, null_value: u64) -> bool {
        self.st.u4 = self.get_byte() as u32;
        if self.st.u4 == 0 {
            return false;
        }
        self.st.u8_ |= null_value;
        self.st.u8 = self.st.u8_;
        true
    }

    #[inline(always)]
    pub fn byte_nulls(&mut self, shift: u8, null_value: u64) -> bool {
        self.st.u4 = self.get_byte() as u32;
        if self.st.u4 == 0 {
            return false;
        }
        self.st.u8_ |= if self.st.u4 == 0xFF { null_value } else { (self.st.u4 as u64) << shift };
        self.st.u8 = self.st.u8_;
        true
    }

    // fixed width

    #[inline(always)]
    pub fn has_1bytes(&mut self, get_case: u32) -> bool {
        0 < self.byte_max - self.byte_ || self.retry_get4(1, get_case)
    }
    #[inline(always)]
    pub fn has_2bytes(&mut self, get_case: u32) -> bool {
        1 < self.byte_max - self.byte_ || self.retry_get4(2, get_case)
    }
    #[inline(always)]
    pub fn has_4bytes(&mut self, get_case: u32) -> bool {
        3 < self.byte_max - self.byte_ || self.retry_get4(4, get_case)
    }
    #[inline(always)]
    pub fn has_8bytes(&mut self, get_case: u32) -> bool {
        7 < self.byte_max - self.byte_ || self.retry_get8(8, get_case)
    }
    #[inline(always)]
    pub fn has_16bytes(&mut self, get_case: u32) -> bool {
        15 < self.byte_max - self.byte_ || self.retry_get16(get_case)
    }

    #[inline(always)]
    pub fn get_bool(&mut self) -> bool {
        self.get_byte() == 1
    }
    #[inline(always)]
    pub fn get_sbyte(&mut self) -> i8 {
        self.get_byte() as i8
    }
    /// The next `N` bytes: the room is checked already ( `has_Nbytes`, `remaining` ).
    #[inline(always)]
    fn take<const N: usize>(&mut self) -> [u8; N] {
        debug_assert!(self.byte_ + N <= self.byte_max && self.byte_max <= self.buffer.len());
        // SAFETY: the caller checked `byte_ + N <= byte_max`; `byte_max` is never past the end of
        // `buffer` - it is set from its length ( `new`, `sub`, `write_in` ) and only narrowed
        // ( a stream, a tunnel )
        let v = unsafe { (self.buffer.as_ptr().add(self.byte_) as *const [u8; N]).read_unaligned() };
        self.byte_ += N;
        v
    }

    /// The fixed-width getters below read what `has_Nbytes` found room for: no second check.
    #[inline(always)]
    pub fn get_byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    #[inline(always)]
    pub fn get_short(&mut self) -> i16 {
        self.get_ushort() as i16
    }
    #[inline(always)]
    pub fn get_ushort(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    #[inline(always)]
    pub fn get_char(&mut self) -> u16 {
        self.get_ushort()
    }
    #[inline(always)]
    pub fn get_int(&mut self) -> i32 {
        self.get_uint() as i32
    }
    #[inline(always)]
    pub fn get_uint(&mut self) -> u32 {
        u32::from_le_bytes(self.take())
    }
    #[inline(always)]
    pub fn get_long(&mut self) -> i64 {
        self.get_ulong() as i64
    }
    #[inline(always)]
    pub fn get_ulong(&mut self) -> u64 {
        u64::from_le_bytes(self.take())
    }
    #[inline(always)]
    pub fn get_int128(&mut self) -> i128 {
        self.get_uint128() as i128
    }
    #[inline(always)]
    pub fn get_uint128(&mut self) -> u128 {
        u128::from_le_bytes(self.take())
    }
    #[inline(always)]
    pub fn get_float(&mut self) -> f32 {
        f32::from_bits(self.get_uint())
    }
    #[inline(always)]
    pub fn get_double(&mut self) -> f64 {
        f64::from_bits(self.get_ulong())
    }

    // into u8

    pub fn get_sbyte_u8(&mut self, get_case: u32) -> bool {
        if 0 < self.remaining() {
            self.st.u8 = self.get_byte() as i8 as u64; // signed, as the resume of a byte the window cut (`mode::INT1`)
            return true;
        }
        self.retry_get4(1, get_case);
        self.st.mode = mode::INT1;
        self.st.resume_cut = Self::resume_int1;
        false
    }

    pub fn get_byte_u8(&mut self, get_case: u32) -> bool {
        if self.remaining() == 0 {
            return self.retry_get8(1, get_case);
        }
        self.st.u8 = self.get_byte() as u64;
        true
    }

    pub fn get_short_u8(&mut self, get_case: u32) -> bool {
        if 1 < self.remaining() {
            self.st.u8 = self.get_short() as u64;
            return true;
        }
        self.retry_get4(2, get_case);
        self.st.mode = mode::INT2;
        self.st.resume_cut = Self::resume_int2;
        false
    }

    pub fn get_ushort_u8(&mut self, get_case: u32) -> bool {
        if self.remaining() < 2 {
            return self.retry_get8(2, get_case);
        }
        self.st.u8 = self.get_ushort() as u64;
        true
    }

    pub fn get_int_u8(&mut self, get_case: u32) -> bool {
        if 3 < self.remaining() {
            self.st.u8 = self.get_int() as u64;
            return true;
        }
        self.retry_get4(4, get_case);
        self.st.mode = mode::INT4;
        self.st.resume_cut = Self::resume_int4;
        false
    }

    pub fn get_uint_u8(&mut self, get_case: u32) -> bool {
        if self.remaining() < 4 {
            return self.retry_get8(4, get_case);
        }
        self.st.u8 = self.get_uint() as u64;
        true
    }

    pub fn get_long_u8(&mut self, get_case: u32) -> bool {
        if self.remaining() < 8 {
            return self.retry_get8(8, get_case);
        }
        self.st.u8 = self.get_ulong();
        true
    }

    pub fn get_ulong_u8(&mut self, get_case: u32) -> bool {
        self.get_long_u8(get_case)
    }

    // 8

    /// `bytes` (1..=8) into `u8` (`try_get8`).
    #[inline(always)]
    pub fn try_get8(&mut self, bytes: i32, get8_case: u32) -> bool {
        if self.remaining() < bytes as usize {
            return self.retry_get8(bytes, get8_case);
        }
        self.st.u8 = self.get8(bytes as usize);
        true
    }

    /// `bytes_left` bytes into `u8` (`try_get8(uint)`).
    #[inline(always)]
    pub fn try_get8_left(&mut self, next_case: u32) -> bool {
        let b = self.st.bytes_left;
        self.try_get8(b, next_case)
    }

    /// Takes what the window holds of a value of `bytes` bytes and parks the rest (`retry_get8`).
    /// Always false.
    #[cold]
    #[inline(never)]
    pub fn retry_get8(&mut self, bytes: i32, get8_case: u32) -> bool {
        let r = self.remaining();
        self.st.bytes_max = bytes;
        self.st.bytes_left = bytes - r as i32;
        self.st.u8 = self.get8(r);
        self.slot().state = get8_case;
        self.st.mode = mode::VAL8;
        self.st.resume_cut = Self::resume_val8;
        false
    }

    // 16

    /// Takes what the window holds of an `Int128` / `UInt128` and parks the rest (`retry_get16`).
    /// Always false.
    #[cold]
    #[inline(never)]
    pub fn retry_get16(&mut self, get16_case: u32) -> bool {
        let r = self.remaining() as i32; // fewer than 16
        self.st.bytes_max = 16;
        self.st.bytes_left = 16 - r;
        self.st.u8 = 0;
        self.st.u8_ = 0;
        self.get16_at(0, r);
        self.slot().state = get16_case;
        self.st.mode = mode::VAL16;
        self.st.resume_cut = Self::resume_val16;
        false
    }

    /// The bytes `at..at + bytes` (of 0..16) of a 16-byte little-endian value into `u8` (the low
    /// 8) and `u8_` (the high 8).
    #[inline]
    fn get16_at(&mut self, at: i32, bytes: i32) {
        let lo = (8 - at).clamp(0, bytes);
        if 0 < lo {
            self.st.u8 |= self.get8(lo as usize) << (at * 8);
        }
        let hi = bytes - lo;
        if 0 < hi {
            self.st.u8_ |= self.get8(hi as usize) << ((at + lo - 8) * 8);
        }
    }

    /// `bytes` (0..=8) little-endian.
    #[inline(always)]
    pub fn get8(&mut self, bytes: usize) -> u64 {
        let at = self.byte_;
        self.byte_ = at + bytes;
        if at + 8 <= self.buffer.len() {
            // one load of the whole word: the bytes past `bytes` are cut off
            let w = u64::from_le_bytes(self.buffer[at..at + 8].try_into().unwrap());
            // the mask of `bytes` (0..=8) bytes with no branch: the shift of 8 bytes wraps to 0, the
            // second half makes it all ones
            return w & ((1u64 << (bytes * 8 & 63)).wrapping_sub(1) | ((bytes >> 3) as u64).wrapping_neg());
        }
        // the end of the window: byte by byte, no copy of a length not known
        let mut w = 0u64;
        for (i, &b) in self.buffer[at..at + bytes].iter().enumerate() {
            w |= (b as u64) << (i * 8);
        }
        w
    }

    // 4

    /// `bytes_left` bytes into `u4` (`try_get4(uint)`).
    #[inline(always)]
    pub fn try_get4_left(&mut self, next_case: u32) -> bool {
        let b = self.st.bytes_left;
        self.try_get4(b, next_case)
    }

    #[inline(always)]
    pub fn try_get4(&mut self, bytes: i32, next_case: u32) -> bool {
        if self.remaining() < bytes as usize {
            return self.retry_get4(bytes, next_case);
        }
        self.st.u4 = self.get4(bytes as usize);
        true
    }

    #[cold]
    #[inline(never)]
    pub fn retry_get4(&mut self, bytes: i32, get4_case: u32) -> bool {
        let r = self.remaining();
        self.st.bytes_max = bytes;
        self.st.bytes_left = bytes - r as i32;
        self.st.u4 = self.get4(r);
        self.slot().state = get4_case;
        self.st.mode = mode::VAL4;
        self.st.resume_cut = Self::resume_val4;
        false
    }

    /// `bytes` (0..=4) little-endian.
    #[inline(always)]
    pub fn get4(&mut self, bytes: usize) -> u32 {
        // a word of its own: a 32-bit core loads no 64 bits, and a value 4 bytes from the end of the window still goes by one load
        let at = self.byte_;
        self.byte_ = at + bytes;
        if at + 4 <= self.buffer.len() {
            let w = u32::from_le_bytes(self.buffer[at..at + 4].try_into().unwrap());
            // the mask of `bytes` (0..=4) bytes with no branch: the shift of 4 bytes wraps to 0, the second half makes it all ones
            return w & ((1u32 << (bytes * 8 & 31)).wrapping_sub(1) | ((bytes >> 2) as u32).wrapping_neg());
        }
        let mut w = 0u32;
        for (i, &b) in self.buffer[at..at + bytes].iter().enumerate() {
            w |= (b as u32) << (i * 8);
        }
        w
    }

    /// Completes the value parked in `u4`: true - the window ran out before it (`not_get4`).
    fn not_get4(&mut self) -> bool {
        let r = self.remaining().min(i32::MAX as usize) as i32; // a window past 2 GB: more than any value needs
        let shift = (self.st.bytes_max - self.st.bytes_left) * 8;
        if r < self.st.bytes_left {
            self.st.u4 |= self.get4(r as usize) << shift;
            self.st.bytes_left -= r;
            return true;
        }
        let left = self.st.bytes_left;
        self.st.u4 |= self.get4(left as usize) << shift;
        false
    }

    // bits

    #[inline(always)]
    pub fn init_bits(&mut self) {
        self.st.bits = 0;
        self.st.bit = 8;
    }

    /// `len_bits` (1..=8) bits: the window holds them (`get_bits<T>(int)`).
    #[inline(always)]
    pub fn get_bits(&mut self, len_bits: i32) -> u32 {
        let st = &mut *self.st;
        if st.bit + len_bits < 9 {
            let ret = st.bits >> st.bit & 0xFF >> (8 - len_bits);
            st.bit += len_bits;
            ret
        } else {
            let b = self.buffer[self.byte_] as u32;
            self.byte_ += 1;
            let ret = (st.bits >> st.bit | b << (8 - st.bit)) & 0xFF >> (8 - len_bits);
            st.bits = b;
            st.bit = st.bit + len_bits - 8;
            ret
        }
    }

    /// The bit stream holds `len_bits` more bits (`has_bits`).
    #[inline(always)]
    pub fn has_bits(&self, len_bits: i32) -> bool {
        len_bits as i64 <= (8 - self.st.bit) as i64 + (((self.byte_max - self.byte_) as i64) << 3) // a window past 256 MB: its bits do not fit an i32
    }

    /// `len_bits` bits into `u4`, or the retry at `this_case` (`try_get_bits`).
    #[inline(always)]
    pub fn try_get_bits(&mut self, len_bits: i32, this_case: u32) -> bool {
        if self.st.bit + len_bits < 9 || self.byte_ < self.byte_max {
            self.st.u4 = self.get_bits(len_bits);
            return true;
        }
        self.retry_at(this_case);
        false
    }

    #[inline(always)]
    pub fn try_get_varint_bits1(&mut self, bits: i32, this_case: u32) -> bool {
        if !self.try_get_bits(bits, this_case) {
            return false;
        }
        self.st.bytes_left = self.st.u4 as i32 + 1;
        self.st.bytes_max = self.st.bytes_left;
        true
    }

    #[inline(always)]
    pub fn try_get_varint_bits(&mut self, bits: i32, this_case: u32) -> bool {
        if !self.try_get_bits(bits, this_case) {
            return false;
        }
        self.st.bytes_left = self.st.u4 as i32;
        self.st.bytes_max = self.st.bytes_left;
        true
    }

    /// A chunk of bit items into `u8`, item 0 lowest, while the stream is on a byte boundary
    /// (`bits8`).
    #[inline(always)]
    pub fn bits8(&mut self, items: i32, bits_per_item: i32) -> i32 {
        if self.st.bit != 8 {
            return 0;
        }
        let mut n = (items.min(64 / bits_per_item) as i64).min(((self.remaining() as i64) << 3) / bits_per_item as i64) as i32;
        n -= n % (8 >> bits_per_item.trailing_zeros());
        if n <= 0 {
            return 0;
        }
        let bytes = (n * bits_per_item >> 3) as usize;
        self.st.u8 = self.get8(bytes);
        n
    }

    // file

    // varint

    /// A varint into `u8` (`try_get_varint`). Whole in the window: one write of the state, `u8` -
    /// the zeroed `u8` and `bytes_left` are for a varint cut by the window only.
    pub fn try_get_varint(&mut self, next_case: u32) -> bool {
        if let Some(v) = self.varint_whole() {
            self.st.u8 = v;
            return true;
        }
        self.st.u8 = 0;
        self.st.bytes_left = 0;
        if self.varint_cut() {
            return true;
        }
        self.slot().state = next_case;
        self.st.mode = mode::VARINT;
        self.st.resume_cut = Self::resume_varint;
        false
    }

    /// A varint the window holds whole, from its start: the value, `byte_` past it; `None` - it is
    /// not whole here.
    #[inline(always)]
    fn varint_whole(&mut self) -> Option<u64> {
        let p = self.byte_;
        if p < self.byte_max && self.buffer[p] < 0x80 {
            self.byte_ = p + 1; // the common case: one byte
            return Some(self.buffer[p] as u64);
        }
        if p + 1 < self.byte_max && self.buffer[p + 1] < 0x80 {
            self.byte_ = p + 2; // two bytes: up to 16 383
            return Some((self.buffer[p] & 0x7F) as u64 | (self.buffer[p + 1] as u64) << 7);
        }
        if p + 8 <= self.byte_max {
            // up to 8 bytes at once: the stop byte found in the word, the 7-bit groups compacted
            // without a loop
            let w = u64::from_le_bytes(self.buffer[p..p + 8].try_into().unwrap());
            let stop = !w & 0x8080_8080_8080_8080;
            if stop != 0 {
                let n = (stop.trailing_zeros() as usize >> 3) + 1;
                let mut x = if n == 8 { w } else { w & ((1u64 << (n * 8)) - 1) } & 0x7F7F_7F7F_7F7F_7F7F;
                x = (x & 0x007F_007F_007F_007F) | ((x & 0x7F00_7F00_7F00_7F00) >> 1);
                x = (x & 0x0000_3FFF_0000_3FFF) | ((x & 0x3FFF_0000_3FFF_0000) >> 2);
                x = (x & 0x0FFF_FFFF) | ((x & 0x0FFF_FFFF_0000_0000) >> 4);
                self.byte_ = p + n;
                return Some(x);
            }
        }
        None
    }

    /// Goes on with the varint in `u8`, its shift in `bytes_left`: true - it is whole.
    pub fn varint(&mut self) -> bool {
        if self.st.bytes_left == 0 {
            if let Some(v) = self.varint_whole() {
                self.st.u8 |= v;
                return true;
            }
        }
        self.varint_cut()
    }

    /// [`Self::varint`] byte by byte: a varint the window cuts, or ends.
    fn varint_cut(&mut self) -> bool {
        while self.byte_ < self.byte_max {
            let b = self.buffer[self.byte_] as u64;
            self.byte_ += 1;
            // past 64 bits a malformed varint adds nothing, and does not panic (`helpers::varint_decode`)
            if b < 0x80 {
                if self.st.bytes_left < 64 {
                    self.st.u8 |= b << self.st.bytes_left;
                }
                return true;
            }
            if self.st.bytes_left < 64 {
                self.st.u8 |= (b & 0x7F) << self.st.bytes_left;
                self.st.bytes_left += 7;
            }
        }
        false
    }

    // dims

    pub fn init_dims(&mut self, size: usize) {
        self.st.u8 = 1;
        if self.st.dims.len() < size {
            self.st.dims.resize(size, 0);
        }
    }

    /// A dimension from `u4`, checked against `max`. Over it the peer broke the protocol: it is
    /// told (OVERFLOW), the stream is broken - `false` - and the connection goes; reading on would
    /// let the peer size the array.
    pub fn dim_read(&mut self, max: i32, index: usize) -> bool {
        let dim = self.st.u4 as i32;
        if max < dim {
            crate::lib::adhoc::connection::receiver::on_error::rx_at(crate::lib::adhoc::connection::receiver::on_error::RxOnError::Overflow, &*self.st, &format_args!("In dim(int max, int index){{}} max < dim : {max} < {dim}"), None);
            self.st.error = Some(RxError::Overflow { got: dim as u32 as u64, max: max as u64 });
            return false;
        }
        self.st.u8 = self.st.u8.wrapping_mul(dim as u64);
        self.st.dims[index] = dim;
        true
    }

    /// A length from `u4`, checked against `max`. Over it the peer broke the protocol: it is told
    /// (OVERFLOW), the stream is broken and the connection goes - the pack is not delivered; the
    /// length is 0 for the rest of this call.
    pub fn length(&mut self, max: i64) -> i64 {
        let len = self.st.u4 as i32 as i64;
        if len <= max {
            return len;
        }
        crate::lib::adhoc::connection::receiver::on_error::rx_at(crate::lib::adhoc::connection::receiver::on_error::RxOnError::Overflow, &*self.st, &format_args!("In length(long max){{}} max < len : {max} < {len}"), None);
        self.st.error = Some(RxError::Overflow { got: len as u64, max: max as u64 });
        self.st.u8 = 0;
        0
    }

    // lengths

    #[inline(always)]
    pub fn get_len0(&mut self, max_items: i32, bytes: i32, next_case: u32) -> bool {
        self.get_len(0, max_items, bytes, next_case)
    }
    #[inline(always)]
    pub fn get_len1(&mut self, max_items: i32, bytes: i32, next_case: u32) -> bool {
        self.get_len(1, max_items, bytes, next_case)
    }
    #[inline(always)]
    pub fn get_len2(&mut self, max_items: i32, bytes: i32, next_case: u32) -> bool {
        self.get_len(2, max_items, bytes, next_case)
    }

    #[inline(always)]
    fn get_len(&mut self, which: u8, max_items: i32, bytes: i32, next_case: u32) -> bool {
        if bytes == 0 {
            let s = self.slot();
            match which {
                0 => s.index_max_0(0),
                1 => s.index_max_1(0),
                _ => s.index_max_2(0),
            };
            return true;
        }
        self.slot().max_items = max_items;
        if self.remaining() < bytes as usize {
            self.retry_get4(bytes, next_case);
            self.st.mode = mode::LEN0 + which;
            self.st.resume_cut = Self::resume_len;
            return false;
        }
        let len = self.get4(bytes as usize) as i32;
        let ok = match which {
            0 => self.slot().check_len0(len),
            1 => self.slot().check_len1(len),
            _ => self.slot().check_len2(len),
        };
        if let Err(e) = ok {
            self.st.error = Some(e);
            return false;
        }
        true
    }

    /// The window holds nothing more: the item at `index` is waited for at `no_index_case`
    /// (`no_index0`).
    #[inline(always)]
    pub fn no_index(&mut self, which: u8, no_index_case: u32, no_index_index: i32) -> bool {
        if 0 < self.remaining() {
            return false;
        }
        self.retry_at(no_index_case);
        let s = self.slot();
        match which {
            0 => s.index0 = no_index_index,
            1 => s.index1 = no_index_index,
            2 => s.index2 = no_index_index,
            _ => s.index3 = no_index_index,
        }
        true
    }

    /// The next byte of nulls: false - all null; else the index of the first non-null
    /// (`find_exist0`).
    #[inline(always)]
    pub fn find_exist(&mut self, which: u8, index: i32) -> bool {
        let nulls = self.get_byte() as u32;
        if nulls == 0 {
            return false;
        }
        let at = index + trailing8zeros(nulls);
        let s = self.slot();
        let max = match which {
            0 => s.index_max0,
            1 => s.index_max1,
            2 => s.index_max2,
            _ => s.index_max3,
        };
        match which {
            0 => s.nulls_0(nulls, index),
            1 => s.nulls_1(nulls, index),
            2 => s.nulls_2(nulls, index),
            _ => s.nulls_3(nulls, index),
        }
        if max <= at {
            self.st.error = Some(RxError::Overflow { got: at as u64, max: max as u64 });
        }
        true
    }

    // bytes

    /// The items of an array of numbers, little-endian: one copy on a little-endian machine
    /// (`get_short` … in a loop). The window holds them: `size_of_val(dst) <= remaining()`.
    #[inline]
    pub fn get_le<T: crate::lib::adhoc::connection::transmitter::Le>(&mut self, dst: &mut [T]) {
        let n = core::mem::size_of_val(dst);
        let src = &self.buffer[self.byte_..self.byte_ + n];
        #[cfg(target_endian = "little")]
        // SAFETY: `Le` - every bit pattern is a value; `src` is `n` bytes, apart from `dst`.
        unsafe {
            core::ptr::copy_nonoverlapping(src.as_ptr(), dst.as_mut_ptr() as *mut u8, n)
        };
        #[cfg(not(target_endian = "little"))]
        for (v, s) in dst.iter_mut().zip(src.chunks_exact(core::mem::size_of::<T>())) {
            *v = T::from_le_slice(s);
        }
        self.byte_ += n;
    }

    /// Up to `dst.len()` bytes into `dst`: as many as the window holds; fewer - the retry at
    /// `retry_case`.
    pub fn get_bytes(&mut self, dst: &mut [u8], retry_case: u32) -> usize {
        let mut n = dst.len();
        if self.remaining() < n {
            n = self.remaining();
            self.retry_at(retry_case);
        }
        dst[..n].copy_from_slice(&self.buffer[self.byte_..self.byte_ + n]);
        self.byte_ += n;
        n
    }

    /// The bytes of the window, up to `bytes`: the caller takes them in place, then closes with
    /// `window_done`.
    #[inline]
    pub fn window(&self, bytes: usize) -> &'a [u8] {
        let n = bytes.min(self.remaining());
        &self.buffer[self.byte_..self.byte_ + n]
    }

    /// `taken` bytes of the window are taken; fewer than `asked` - the retry at `retry_case`.
    #[inline]
    pub fn window_done(&mut self, taken: usize, asked: usize, retry_case: u32) -> usize {
        self.byte_ += taken;
        if taken < asked {
            self.retry_at(retry_case);
        }
        taken
    }

    // string

}

impl RxSlot {
    pub fn check_len0(&mut self, len: i32) -> Result<(), RxError> {
        if self.max_items < self.index_max_0(len) {
            return Err(RxError::Overflow { got: len as u64, max: self.max_items as u64 });
        }
        Ok(())
    }
    pub fn check_len1(&mut self, len: i32) -> Result<(), RxError> {
        if self.max_items < self.index_max_1(len) {
            return Err(RxError::Overflow { got: len as u64, max: self.max_items as u64 });
        }
        Ok(())
    }
    pub fn check_len2(&mut self, len: i32) -> Result<(), RxError> {
        if self.max_items < self.index_max_2(len) {
            return Err(RxError::Overflow { got: len as u64, max: self.max_items as u64 });
        }
        Ok(())
    }
}

/// A one-shot receiver of one pack (`Receiver.Virtual`): it parses the pack set by
/// [`set_bytes_dst`](Self::set_bytes_dst) from the pieces [`write`](Self::write) is given, one
/// after another, of any size - from a file, a byte array, a test - with no connection.
pub struct Virtual<D: BytesDst> {
    st: RxState,
    one: One<D>,
}

/// The pack of a [`Virtual`], the id it is to come with, and whether it is whole.
struct One<D> {
    dst: Option<D>,
    id: u32,
    whole: bool,
}

impl<D: BytesDst> RxHost for One<D> {
    type RxSlots = RxWhole<1, { crate::lib::adhoc::connection::levels::DEPTH_MAX }>;
    #[inline]
    fn on_receiving(&mut self, _src: &mut Rx<'_>, id: u32) -> bool {
        self.dst.is_some() && !self.whole && id == self.id
    }
    #[inline]
    fn put_bytes(&mut self, src: &mut Rx<'_>) -> bool {
        self.dst.as_mut().is_none_or(|d| d.put_bytes(src))
    }
    #[inline]
    fn on_received(&mut self, _st: &mut RxState) {
        self.whole = true;
    }
}

impl<D: BytesDst> Virtual<D> {
    /// `id_bytes` - the bytes of a pack id of the protocol.
    pub fn new(id_bytes: i32) -> Self {
        Self { st: RxState::new(id_bytes), one: One { dst: None, id: 0, whole: false } }
    }

    /// The pack to fill, and its id: before [`write`](Self::write). A pack in progress is dropped.
    pub fn set_bytes_dst(&mut self, dst: D, id: u32) {
        self.st.abandon();
        self.st.error = None;
        self.one = One { dst: Some(dst), id, whole: false };
    }

    /// Parses `src` from where the previous piece stopped. Returns the bytes taken - behind the end
    /// of the pack none is; negative - the bytes are not of the pack set (another id, a value out
    /// of its limits): [`error`](Self::error) says why.
    pub fn write(&mut self, src: &[u8]) -> isize {
        if self.one.whole {
            return 0;
        }
        let (n, done) = self.st.write(src, &mut self.one);
        if done {
            self.one.on_received(&mut self.st);
        }
        n
    }

    /// Why [`write`](Self::write) gave up.
    #[inline]
    pub fn error(&self) -> Option<&RxError> {
        self.st.error.as_ref()
    }

    /// The pack, once it is whole.
    pub fn take(&mut self) -> Option<D> {
        if !self.one.whole {
            return None;
        }
        self.one.whole = false;
        self.one.dst.take()
    }
}

/// The bytes of the network straight into the receiver `H` of a connection, with no framing: a
/// stream transport (TCP, a WebSocket) keeps the bytes whole and in order, the packs delimit
/// themselves. The bytes are parsed where they lie.
pub struct Receiver<H: RxHost> {
    host: core::mem::ManuallyDrop<H>,
    /// The slots of `rx`: lent to it at each call ( the receiver moves with them ).
    slots: H::RxSlots,
    rx: RxState,
    /// Requests stopping immediately after the current packet so [`crate::lib::network::reseat`]
    /// can transfer trailing bytes to another session.
    stop: Option<alloc::sync::Arc<core::sync::atomic::AtomicBool>>,
    /// A new socket of the session, and a guaranteed pack in progress: the packs the two sides
    /// agree by come first ([`crate::lib::adhoc::connection::control`]), read by a parse of their
    /// own until the answer to the position named ( the journal: [`RxHost::journal`] ).
    greeting: bool,
    /// That parse: the pack in progress waits in `rx` meanwhile. On the heap: only a session that goes on on a new socket has it,
    /// every receiver is the smaller by a state.
    greet_rx: Option<Box<RxState>>,
    /// The bytes taken and the clock when the speed was measured last ([`RxHost::speed`]).
    speed_mark: i64,
    speed_at: i64,
    /// The host and the parse went to the session with the guaranteed pack in progress
    /// ([`BytesDst::suspend`]): the host is not this receiver's to drop.
    ///
    /// [`BytesDst::suspend`]: crate::lib::adhoc::BytesDst::suspend
    hollow: bool,
}

/// The host goes with the receiver, unless the session took it (`hollow`).
impl<H: RxHost> Drop for Receiver<H> {
    fn drop(&mut self) {
        if !self.hollow {
            // SAFETY: the host is there - nothing took it
            unsafe { core::mem::ManuallyDrop::drop(&mut self.host) }
        }
    }
}

impl<H: RxHost + Send> Receiver<H> {
    /// `id_bytes` - the bytes of a pack id with the address of its actor (`Receiver::ID_BYTES` of
    /// the generated code). A session whose socket was lost in the middle of a guaranteed pack goes
    /// on with the parse it kept: the host and the state of the receiver of that socket, the packs
    /// of the agreement first.
    pub fn new(host: H, id_bytes: i32) -> Self {
        let mut r = Self { host: core::mem::ManuallyDrop::new(host), slots: H::RxSlots::default(), rx: RxState::lent(id_bytes), stop: None, greeting: false, greet_rx: None, speed_mark: 0, speed_at: crate::lib::adhoc::sys::now_nanos(), hollow: false };
        if let Some(j) = H::journal() {
            (j.go_on)(&mut r);
        }
        r
    }

    /// The receiver of a connection, as [`new`](Self::new) with the keys of its session ( [`keys`](Self::keys) ), the keys of its
    /// Envelope stages ( [`envelope`](Self::envelope) ) and the flag of a move ( [`stop`](Self::stop) ): made in its place on the
    /// heap - no copy of the receiver on the stack ( a microcontroller has little of it ), no keys made to be replaced.
    pub fn boxed(host: H, id_bytes: i32, keys: Option<alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>>, envelope: Option<alloc::sync::Arc<dyn core::any::Any + Send + Sync>>, stop: Option<alloc::sync::Arc<core::sync::atomic::AtomicBool>>) -> Box<Self> {
        let mut b = Box::<Self>::new_uninit();
        let p = b.as_mut_ptr();
        // SAFETY: every field written, each in its place - the state of the parse straight into the box ( a value of it would be
        // made on the stack and copied )
        let mut r = unsafe {
            core::ptr::addr_of_mut!((*p).host).write(core::mem::ManuallyDrop::new(host));
            core::ptr::addr_of_mut!((*p).slots).write(H::RxSlots::default());
            RxState::keyed_at(&mut *core::ptr::addr_of_mut!((*p).rx).cast::<core::mem::MaybeUninit<RxState>>(), id_bytes, keys, false);
            core::ptr::addr_of_mut!((*p).stop).write(stop);
            core::ptr::addr_of_mut!((*p).greeting).write(false);
            core::ptr::addr_of_mut!((*p).greet_rx).write(None);
            core::ptr::addr_of_mut!((*p).speed_mark).write(0);
            core::ptr::addr_of_mut!((*p).speed_at).write(crate::lib::adhoc::sys::now_nanos());
            core::ptr::addr_of_mut!((*p).hollow).write(false);
            if false {
                // every field is above: a field added and not written there does not build
                let Self { host: _, slots: _, rx: _, stop: _, greeting: _, greet_rx: _, speed_mark: _, speed_at: _, hollow: _ } = &*p;
            }
            b.assume_init()
        };
        if let Some(j) = H::journal() {
            (j.go_on)(&mut r);
        }
        r.rx.envelope = envelope;
        r
    }
}

impl<H: RxHost> Receiver<H> {

    /// The keys of the session: a ChaCha20 stage of a pack chain finds the key a pack names there.
    pub fn keys(mut self, keys: alloc::sync::Arc<dyn crate::lib::adhoc::connection::Secrets>) -> Self {
        self.rx.keys = Some(keys);
        self
    }

    /// The keys of the Envelope stages of the connection ( [`crate::lib::chain::Envelope`] ).
    pub fn envelope(mut self, envelope: alloc::sync::Arc<dyn core::any::Any + Send + Sync>) -> Self {
        self.rx.envelope = Some(envelope);
        self
    }

    /// The flag a session that moves onto the transport sets: the parse stops behind the pack it
    /// came in (`Reseat::stop`).
    pub fn stop(mut self, stop: alloc::sync::Arc<core::sync::atomic::AtomicBool>) -> Self {
        self.stop = Some(stop);
        self
    }

    pub fn host(&self) -> &H {
        &self.host
    }

    /// Between packs: no pack, nor a pack id, is received in part.
    pub fn idle(&self) -> bool {
        self.rx.idle()
    }

    /// The speed the bytes are taken at, into the field the host names ([`RxHost::speed`]): the
    /// bytes taken since the last measure, over the time since then - measured once 10 ms at least
    /// went by, a pause longer than a second is not counted. Not averaged: the speed now. The clock
    /// of the loop pass.
    #[inline]
    fn measure(&mut self) {
        let Some(speed) = self.host.speed() else { return };
        let now = crate::lib::adhoc::sys::now_nanos(); // the clock of the loop pass: no reading a receive call
        let t = now - self.speed_at;
        if t < 10_000_000 {
            return;
        }
        let consumed = self.rx.consumed();
        if t < 1_000_000_000 {
            // what came since the last measure, over the time it took - not a pause
            speed.store(crate::lib::adhoc::sys::per_second(consumed - self.speed_mark, t), core::sync::atomic::Ordering::Relaxed);
        }
        self.speed_at = now;
        self.speed_mark = consumed;
    }

    /// The pack in flight is dropped: the next bytes start a pack, and the host ends what it fed
    /// with this one.
    pub fn abandon(&mut self) {
        dropped(&mut self.rx, &mut *self.host);
    }
}

/// The pack in flight is dropped (a framing error, an error of the receive, the stream jumped):
/// what the host fed with it ends too, and a guaranteed one is not received - the position stays at
/// its start, the peer sends it again from there.
pub(crate) fn dropped<H: RxHost>(rx: &mut RxState, host: &mut H) {
    rx.abandon();
    host.on_abandon();
    if let Some(j) = H::journal() {
        (j.drop_pack)(host);
    }
}

impl<H: RxHost + Send> crate::lib::adhoc::BytesDst for Receiver<H> {
    /// The socket of a stream under the session is gone, and the session parks: the guaranteed pack
    /// in progress goes to the session with the host and the state of this receiver - the receiver
    /// of the next socket goes on with it from the byte it was cut at, or drops it when the peer's
    /// journal does not hold it any more. Anything else in progress will never be completed:
    /// dropped now.
    fn suspend(&mut self) {
        if self.hollow {
            return;
        }
        match H::journal() {
            Some(j) => (j.suspend)(self),
            None => Receiver::abandon(self),
        }
    }

    /// The stream goes on from `position` of the peer's journal, past bytes never received: the
    /// pack in flight is dropped, a pack starts at `position`, and the session hears it.
    fn lost(&mut self, position: i64) {
        Receiver::abandon(self);
        if let Some(j) = H::journal() {
            (j.moved)(&*self.host, position);
        }
        self.host.on_lost();
    }

    fn abandon(&mut self) {
        Receiver::abandon(self);
    }

    /// The bytes that follow come from the peer's journal, from the position this receiver named: a
    /// guaranteed pack in progress goes on; one of no guarantee, or a pack id read in part, is
    /// dropped.
    fn continue_(&mut self) {
        if !H::journal().is_some_and(|j| (j.in_pack)(&*self.host)) {
            Receiver::abandon(self);
        }
    }

    /// The position in the peer's journal, the guaranteed pack in progress counted.
    #[inline]
    fn received(&self) -> i64 {
        let consumed = self.rx.consumed();
        H::journal().map_or(-1, |j| (j.received_at)(&*self.host, consumed))
    }

    /// Between packs, and no guaranteed pack in progress the session keeps to go on with.
    #[inline]
    fn idle(&self) -> bool {
        self.rx.idle() && !H::journal().is_some_and(|j| (j.in_pack)(&*self.host))
    }

    fn broken(&self) -> bool {
        broken(&self.rx)
    }

    /// The bytes are parsed where the transport read them: what a parked relay does not take stays
    /// there, and a relay may take the storage over.
    fn on_block(&mut self, block: &crate::lib::adhoc::buf::RxBuf, at: usize, end: usize) -> Option<usize> {
        let mut from = at;
        if let Some(j) = H::journal() {
            if self.greeting {
                // SAFETY: `[at, end)` are the connection's own bytes
                from += (j.greet)(self, unsafe { block.slice(at, end) })?;
                if self.greeting || from == end {
                    return Some(from - at);
                }
            }
        }
        self.rx.lend(crate::lib::adhoc::connection::levels::Lend::lend(&mut self.slots));
        let n = self.rx.write_all_block(block, from, end, &mut *self.host, self.stop.as_deref());
        self.measure();
        if n < 0 { None } else { Some(from - at + n as usize) }
    }

    /// The bytes are parsed where they lie: what a parked relay does not take stays with whoever
    /// offered them.
    fn on_part(&mut self, bytes: &[u8]) -> Option<usize> {
        let mut from = 0;
        if let Some(j) = H::journal() {
            if self.greeting {
                from = (j.greet)(self, bytes)?;
                if self.greeting || from == bytes.len() {
                    return Some(from);
                }
            }
        }
        self.rx.lend(crate::lib::adhoc::connection::levels::Lend::lend(&mut self.slots));
        let n = self.rx.write_all_until(&bytes[from..], &mut *self.host, self.stop.as_deref());
        self.measure();
        if n < 0 { None } else { Some(from + n as usize) }
    }

    /// All of them, or false: a caller that cannot keep what is refused.
    fn on_bytes(&mut self, bytes: &[u8]) -> bool {
        self.on_part(bytes) == Some(bytes.len())
    }

    /// The bytes of a record in the clear: frames of tunnels with a Noise of their own only
    /// ([`RxHost::clear`]), whole - anything else breaks the stream. The packs of the agreement are
    /// sealed.
    fn on_clear(&mut self, bytes: &[u8]) -> Option<usize> {
        if self.greeting {
            return None;
        }
        self.rx.clear = true;
        self.rx.lend(crate::lib::adhoc::connection::levels::Lend::lend(&mut self.slots));
        let n = self.rx.write_all_until(bytes, &mut *self.host, self.stop.as_deref());
        self.rx.clear = false;
        self.measure();
        if n < 0 { None } else { Some(n as usize) }
    }
}

/// What a pack of the peer means to the receiving side ([`Control::heard`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// Nothing for the receiver: a confirmation, the peer's position.
    Nothing,
    /// The peer's journal does not hold the position named: its stream goes on from this one, a
    /// pack in progress is dropped.
    Lost(i64),
    /// The peer's journal goes on from the position named: a guaranteed pack in progress goes on.
    Ok(i64),
}

/// The receive cannot go on past `rx`'s error: an unknown pack id is a loss - the bytes may be of
/// another version of the protocol, the session may park; any other error broke the stream for
/// good.
#[inline]
pub(crate) fn broken(rx: &RxState) -> bool {
    rx.error.as_ref().is_some_and(|e| !matches!(e, RxError::InvalidId(_)))
}

pub mod bytes_copy;
#[path = "rx_on_error.rs"]
pub mod on_error;
pub mod position;
// the strings of packs: the core keeps only `RxState::resume_cut`; not `string` - the name of `alloc::string`
#[path = "rx_string.rs"]
mod strings;
pub use position::Position;
pub(crate) use position::Persist;
