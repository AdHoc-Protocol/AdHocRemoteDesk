// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Receiver positions within the peer's guaranteed-byte journal.
//!
//! Tracks packet boundaries and committed bytes so a transport can acknowledge progress and resume
//! a guaranteed packet after interruption. The journal of the receiver: the core names none of it - the generated host of a
//! connection with a journal ( `[Resumable]`, `[UDP]` ) hands its operations to the core ( [`journal`], `RxHost::journal` ).


use alloc::{boxed::Box, format, vec::Vec};

use super::{dropped, Heard, Journal, Receiver, RxHost, RxState};

/// The position of the receiving side in the peer's journal: the bytes of the guaranteed packs
/// taken whole, and of the one in progress. It lives with the session, and so does the parse of a
/// guaranteed pack a lost socket cut: the receiver of the next socket takes it over and goes on
/// from the byte it was cut at.
pub struct Position {
    pub(crate) guarded: i64,
    /// Where the guaranteed pack in progress started in the stream of the receiver; -1 - none.
    from: i64,
    pub(crate) positioned: bool,
    told: i64,
    /// The bytes of the stream the receiver had taken at the end of its last receive call, or when
    /// its socket was lost: the bytes of the pack in progress it has ([`Position::named`]).
    seen: i64,
    /// The id of the guaranteed pack in progress: told when it is dropped half-way.
    id: u32,
    /// The parse of the guaranteed pack in progress the receiver of a lost socket left (its host
    /// and its state): the receiver of the next socket of the session takes it over
    /// ([`super::Receiver::new`]).
    parked: Option<Parked>,
    /// The header of the files of the session ([`crate::lib::adhoc::connection::control::Control`]): the position is stored
    /// into it as it moves - the next process goes on from it. Null: the session lives in memory.
    pub(crate) head: core::sync::atomic::AtomicPtr<u8>,
    /// The control of the session, once it gave the files: the position goes to the disk as it says
    /// ([`Control::durable`](crate::lib::adhoc::connection::control::Control::durable)). It lives in the connection, as the
    /// position does.
    pub(crate) control: core::sync::atomic::AtomicPtr<()>,
    /// What the files of the session do as the position moves: control set it with them; none - the session lives in memory.
    pub(crate) persist: Option<&'static Persist>,
}

/// What the files of a session ( `control` ) do as the position of its receiver moves: one call through a pointer a move.
pub(crate) struct Persist {
    /// The peer's stream goes on from this position of its journal.
    pub(crate) moved: unsafe fn(&Position, i64),
    /// The end of a receive call: the position behind the guaranteed packs taken stored; the position to confirm, no pack end
    /// past what the disk has.
    pub(crate) due: unsafe fn(&Position, i64) -> i64,
}

/// A value of the type the receiver of a session parks, kept with no lifetime of its own: its type
/// is told by its name - the receivers of one session are of one type -, it is dropped with the
/// session when no receiver takes it.
pub(crate) struct Parked {
    ptr: *mut (),
    kind: &'static str,
    drop: unsafe fn(*mut ()),
}

// SAFETY: made of a value that is `Send` only ([`Position::park`])
unsafe impl Send for Parked {}

impl Drop for Parked {
    fn drop(&mut self) {
        // SAFETY: the box made by `park`, of the type `drop` was made for, not taken
        unsafe { (self.drop)(self.ptr) }
    }
}

unsafe fn drop_box<T>(p: *mut ()) {
    drop(Box::from_raw(p as *mut T));
}

impl Default for Position {
    fn default() -> Self {
        Self { guarded: 0, from: -1, positioned: false, told: i64::MAX, seen: 0, id: 0, parked: None, head: core::sync::atomic::AtomicPtr::new(core::ptr::null_mut()), control: core::sync::atomic::AtomicPtr::new(core::ptr::null_mut()), persist: None }
    }
}

impl Position {
    /// Records the start of guaranteed packet `id` at stream offset `at`. Use
    /// [`super::Rx::pack_at`] to obtain its offset before the identifier.
    #[inline]
    pub fn start(&mut self, at: i64, id: u32) {
        self.from = at;
        self.id = id;
    }

    /// The id of the guaranteed pack in progress.
    #[inline]
    pub fn id(&self) -> u32 {
        self.id
    }

    /// The position this receiver names to the peer (`CONTINUE`): behind the bytes it has, those of
    /// the guaranteed pack in progress counted; -1 - none is known.
    #[inline]
    pub fn named(&self) -> i64 {
        if !self.positioned {
            -1
        } else if self.from < 0 {
            self.guarded
        } else {
            self.guarded + self.seen - self.from
        }
    }

    /// The socket of the receiver is gone with `consumed` bytes of the stream taken, and the parse
    /// of the guaranteed pack in progress is kept for the next one (`parse`).
    pub(crate) fn park<T: Send>(&mut self, consumed: i64, parse: T) {
        self.seen = consumed;
        self.parked = Some(Parked { ptr: Box::into_raw(Box::new(parse)) as *mut (), kind: core::any::type_name::<T>(), drop: drop_box::<T> });
    }

    /// The parse a receiver of a lost socket kept, taken by the receiver of the next one: `None` -
    /// none, or of another type (dropped then: the pack starts over).
    #[inline]
    pub(crate) fn take_parked<T>(&mut self) -> Option<T> {
        let p = self.parked.take()?;
        if p.kind != core::any::type_name::<T>() {
            self.from = -1;
            return None;
        }
        let p = core::mem::ManuallyDrop::new(p);
        // SAFETY: the box `park` made of a `T`; the `Parked` is forgotten, the box is this one's
        // now
        Some(*unsafe { Box::from_raw(p.ptr as *mut T) })
    }

    /// The pack in progress is whole and ends at `end` of the stream of the socket
    /// ([`RxState::consumed`]): a guaranteed one moves the position behind its last byte.
    ///
    /// [`RxState::consumed`]: crate::lib::adhoc::connection::receiver::RxState::consumed
    #[inline]
    pub fn whole(&mut self, end: i64) {
        if 0 <= self.from {
            self.guarded += end - self.from;
            self.from = -1;
        }
    }

    /// The guaranteed pack in progress is dropped: it is not received, the position stays at its
    /// start.
    #[inline]
    pub fn drop_pack(&mut self) {
        self.from = -1;
    }

    /// The position in the peer's journal behind the last guaranteed pack received whole; -1 - none
    /// is known.
    #[inline]
    pub fn received(&self) -> i64 {
        if self.positioned { self.guarded } else { -1 }
    }

    /// The position in the peer's journal, the bytes of the guaranteed pack in progress up to
    /// `consumed` of the stream counted: what a datagram transport reports - the peer sends on from
    /// the byte a loss cut a pack at. -1 - none is known.
    #[inline]
    pub fn received_at(&self, consumed: i64) -> i64 {
        if !self.positioned {
            -1
        } else if self.from < 0 {
            self.guarded
        } else {
            self.guarded + consumed - self.from
        }
    }

    /// A guaranteed pack is in progress.
    #[inline]
    pub fn in_pack(&self) -> bool {
        0 <= self.from
    }

    /// The peer's stream goes on from `position` of its journal, with a pack that starts there.
    pub fn position(&mut self, position: i64) {
        self.from = -1;
        self.guarded = position;
        self.told = position;
        self.positioned = true;
        if let Some(p) = self.persist {
            // SAFETY: the control and the header live in the connection, as this position does
            unsafe { (p.moved)(self, position) };
        }
    }

    /// The session is over: the position is of no journal any more, a pack kept of it goes.
    pub fn unpositioned(&mut self) {
        let head = core::mem::take(&mut self.head);
        let control = core::mem::take(&mut self.control);
        let persist = self.persist;
        *self = Self::default();
        self.head = head; // the files of the session go with it ( Control::ended )
        self.control = control;
        self.persist = persist;
    }

    /// Appends the position of this receiver for the process that takes the session up after this
    /// one: behind the last guaranteed pack received whole. A pack in progress is not taken along -
    /// its bytes went to an object of this process; the peer's journal holds it from its start, and
    /// sends it again.
    pub fn save(&self, out: &mut Vec<u8>) {
        out.push(self.positioned as u8);
        out.extend_from_slice(&self.guarded.to_le_bytes());
    }

    /// The end of a receive call that took the stream up to `consumed`: how many borders of a step
    /// (`1 << shift` bytes) the guaranteed packs taken crossed since the last call - a `Confirm_`
    /// for each. The bytes of a guaranteed pack in progress count: a pack larger than the journal
    /// of the peer goes on while it is received.
    #[inline]
    pub fn due(&mut self, consumed: i64, shift: u32) -> u32 {
        self.seen = consumed;
        if !self.positioned {
            return 0;
        }
        let mut at = self.received_at(consumed);
        if let Some(p) = self.persist {
            // SAFETY: the control set it, and lives in the connection as this does
            at = unsafe { (p.due)(self, at) };
        }
        let borders = (at >> shift) - (self.told >> shift);
        if borders <= 0 {
            return 0;
        }
        self.told = at;
        borders as u32
    }

    /// The two sides agreed on `at` (`Ok_`): the steps are counted from it.
    #[inline]
    pub fn counted_from(&mut self, at: i64) {
        self.told = at;
    }
}

/// The host of a receiver that counts its guaranteed packs in the peer's journal ( `[Resumable]`, `[UDP]` ): the generated
/// receiver of such a connection, which hands [`journal`] to the core ( `RxHost::journal` ).
pub trait Journaled: RxHost + Send + Sized {
    /// The position of this receiver in the peer's journal: a field of the session its receiver alone touches - on the thread
    /// that runs the connection, or before the session carries anything ( no lock, as the parse itself ).
    fn position(&self) -> &crate::lib::adhoc::utils::OwnCell<Position>;
}

/// The operations of the journal of the receiver of `H`, for `RxHost::journal`: a constant - the core calls them directly.
#[inline(always)]
pub const fn journal<H: Journaled>() -> Journal<H> {
    Journal { go_on: go_on::<H>, greet: greet::<H>, suspend: suspend::<H>, drop_pack: drop_pack::<H>, moved: moved::<H>, in_pack: in_pack::<H>, received_at: received_at::<H> }
}

/// The position of the receiver `host` serves, lent to `f`.
#[inline(always)]
fn positioned<H: Journaled, R>(host: &H, f: impl FnOnce(&mut Position) -> R) -> R {
    // SAFETY: the receiver that serves `host` runs on the thread of its connection, or before the session carries anything -
    // the one place its position is touched; nothing of the receive lends it again inside `f`
    unsafe { host.position().lend(f) }
}

fn drop_pack<H: Journaled>(host: &H) {
    positioned(host, |p| p.drop_pack())
}

fn moved<H: Journaled>(host: &H, at: i64) {
    positioned(host, |p| p.position(at))
}

fn in_pack<H: Journaled>(host: &H) -> bool {
    positioned(host, |p| p.in_pack())
}

fn received_at<H: Journaled>(host: &H, consumed: i64) -> i64 {
    positioned(host, |p| p.received_at(consumed))
}

/// A session whose socket was lost in the middle of a guaranteed pack: the host and the state of the receiver of that socket
/// go on in `r`, the receiver of a new one, the packs of the agreement first - with the keys of `r`.
fn go_on<H: Journaled>(r: &mut Receiver<H>) {
    let Some((host, mut rx)) = positioned(&*r.host, |p| p.take_parked::<(H, RxState)>()) else { return };
    let id_bytes = r.rx.id_bytes;
    // SAFETY: the fresh host is replaced right away, never used again
    unsafe { core::mem::ManuallyDrop::drop(&mut r.host) };
    r.host = core::mem::ManuallyDrop::new(host);
    core::mem::swap(&mut rx.keys, &mut r.rx.keys);
    r.rx = rx;
    r.speed_mark = r.rx.consumed();
    r.greeting = true;
    r.greet_rx = Some(RxState::greeter(id_bytes, r.rx.keys.clone()));
}

/// The packs of the agreement on a new socket, ahead of the guaranteed pack in progress: how many bytes of `src` they took.
/// They are parsed by the generated code in a state of their own ( [`RxState::greeting`] ): the pack in progress waits in `rx`, its
/// position stays. The answer to the position named ends them. `None` - not a pack of the agreement: the stream is not the
/// one agreed on, the pack is dropped and the link with it.
fn greet<H: Journaled>(r: &mut Receiver<H>, src: &[u8]) -> Option<usize> {
    let id_bytes = r.rx.id_bytes;
    let keys = &r.rx.keys;
    let rx = r.greet_rx.get_or_insert_with(|| RxState::greeter(id_bytes, keys.clone())); // in place: no copy of the state on the stack
    let n = rx.write_all_until(src, &mut *r.host, None);
    let heard = core::mem::replace(&mut rx.heard, Heard::Nothing);
    if n < 0 {
        let at = positioned(&*r.host, |p| p.named());
        lose(r, at);
        return None;
    }
    match heard {
        Heard::Lost(at) => lose(r, at),
        Heard::Ok(at) => {
            r.greeting = false;
            if positioned(&*r.host, |p| p.named() != at) {
                lose(r, at);
            } else {
                positioned(&*r.host, |p| p.counted_from(at)); // the steps are counted from the position agreed on
            }
        }
        Heard::Nothing => {}
    }
    Some(n as usize)
}

/// The journal of the peer does not hold the bytes of the guaranteed pack in progress: it is dropped - told to the handler of
/// the transport -, the peer's stream goes on from `at`, the session hears it. Rare, and its text is long: out of the frame
/// of [`greet`].
#[cold]
#[inline(never)]
fn lose<H: Journaled>(r: &mut Receiver<H>, at: i64) {
    r.greeting = false;
    let id = positioned(&*r.host, |p| p.id());
    r.host.failure(&crate::lib::adhoc::connection::receiver::Dropped::lost(id as i32, at));
    dropped(&mut r.rx, &mut *r.host);
    positioned(&*r.host, |p| p.position(at));
    r.host.on_lost();
}

/// The socket of a stream under the session is gone, and the session parks: the guaranteed pack in progress goes to the
/// session with the host and the state of the receiver `r` - the receiver of the next socket goes on with it from the byte it
/// was cut at ( [`go_on`] ), or drops it when the peer's journal does not hold it any more. Anything else in progress will
/// never be completed: dropped now.
fn suspend<H: Journaled>(r: &mut Receiver<H>) {
    // SAFETY: the position lives in the connection the host holds: the host moves, the connection stays where it is
    let pm = unsafe { &*(r.host.position() as *const crate::lib::adhoc::utils::OwnCell<Position>) };
    // SAFETY: the receiver suspends on the thread of its connection
    if !unsafe { pm.lend(|p| p.in_pack()) } {
        Receiver::abandon(r);
        return;
    }
    r.greeting = false;
    r.greet_rx = None;
    let consumed = r.rx.consumed();
    let id_bytes = r.rx.id_bytes;
    r.rx.own::<<H::RxSlots as crate::lib::adhoc::connection::levels::Lend<super::RxSlot>>::Slot>(); // the slots of r stay with r
    let rx = core::mem::replace(&mut r.rx, RxState::lent(id_bytes));
    r.hollow = true;
    // SAFETY: `hollow` - the host is not dropped here, nor used again
    let host = unsafe { core::mem::ManuallyDrop::take(&mut r.host) };
    unsafe { pm.lend(|p| p.park(consumed, (host, rx))) }; // SAFETY: as above
}
