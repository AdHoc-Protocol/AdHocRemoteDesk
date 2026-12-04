// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Receive storage and default buffer sizing for transport connections.
//!
//! [`RxBuf`] keeps received bytes available while a sink applies backpressure. A relay may take the
//! allocation and replace it with storage of the same length. Output copies retained bytes into the
//! transport's transmit buffer.

use alloc::{boxed::Box, vec};

/// A buffer of the transport: a fixed run of bytes.
pub type Buf = Box<[u8]>;

/// The size of the send and of the receive buffer of a connection by default.
pub const BUFFER_SIZE: usize = 1024;

use core::cell::{Cell, UnsafeCell};

// RxBuf: the receive buffer of a connection

/// Receive allocation retained while a connection consumes its input.
///
/// [`take`](Self::take) exchanges the allocation with relay storage of equal length, avoiding a
/// payload copy. The transport accesses this state on its owning loop. The buffer can move to
/// another thread, but cannot be shared between threads: it is `Send`, not `Sync`.
pub struct RxBuf {
    bytes: UnsafeCell<Buf>,
    /// Where the bytes received end, when the storage may be taken over - nothing behind a region
    /// that runs to here is the connection's; 0 - it may not (a WebSocket's frames behind the region,
    /// a decrypting layer's bytes).
    filled: Cell<usize>,
}

impl RxBuf {
    /// A buffer of `size` bytes.
    pub fn new(size: usize) -> Box<RxBuf> {
        Box::new(RxBuf {
            bytes: UnsafeCell::new(vec![0u8; size].into_boxed_slice()),
            filled: Cell::new(0),
        })
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        // SAFETY: the storage is replaced only by `take`, on the loop of the connection
        unsafe { (&*self.bytes.get()).len() }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut u8 {
        // SAFETY: as in `len`
        unsafe { (&mut *self.bytes.get()).as_mut_ptr() }
    }

    /// Borrows bytes in `[at, end)`.
    ///
    /// # Safety
    ///
    /// Bounds must satisfy `at <= end && end <= self.len()`. The storage must remain allocated and
    /// must not be exchanged through `take` for the returned lifetime. No overlapping bytes may be
    /// mutated while the slice is borrowed.
    #[inline(always)]
    pub unsafe fn slice(&self, at: usize, end: usize) -> &[u8] {
        assert!(at <= end && end <= self.len(), "receive buffer range is out of bounds");
        core::slice::from_raw_parts(self.as_ptr().add(at), end - at)
    }

    /// Mutably borrows bytes in `[at, end)`.
    ///
    /// # Safety
    ///
    /// Bounds must satisfy `at <= end && end <= self.len()`. The storage must remain allocated and
    /// must not be exchanged through `take` for the returned lifetime. The caller must ensure
    /// exclusive access to the selected range, with no overlapping reads or writes.
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn slice_mut(&self, at: usize, end: usize) -> &mut [u8] {
        assert!(at <= end && end <= self.len(), "receive buffer range is out of bounds");
        core::slice::from_raw_parts_mut(self.as_ptr().add(at), end - at)
    }

    /// The bytes received end at `end`, and the storage may be taken over by a region that runs to
    /// there; 0 - it may not.
    #[inline(always)]
    pub fn set_filled(&self, end: usize) {
        self.filled.set(end);
    }

    /// A window ending at `end` runs to the end of the bytes received: its storage may be taken
    /// over ([`take`](Self::take)).
    #[inline(always)]
    pub fn ends_at(&self, end: *const u8) -> bool {
        let f = self.filled.get();
        f != 0 && self.as_ptr().wrapping_add(f) as *const u8 == end
    }

    /// As [`take`](Self::take), `with` of any length: the whole-record buffer of a chain, and back.
    #[inline]
    pub(crate) fn swap(&self, with: Buf) -> Buf {
        self.filled.set(0);
        // SAFETY: on the loop of the connection, between its reads
        unsafe { core::mem::replace(&mut *self.bytes.get(), with) }
    }

    /// Exchanges the receive allocation with `with`, returning the previous allocation without
    /// copying payload bytes. The replacement must have the same length. Call only between buffer
    /// accesses on the owning transport loop, after outstanding slices are no longer used.
    ///
    /// # Panics
    ///
    /// Panics if the replacement has a different length.
    #[inline]
    pub fn take(&self, with: Buf) -> Buf {
        assert_eq!(with.len(), self.len(), "replacement receive buffer has a different length");
        self.filled.set(0);
        // SAFETY: on the loop of the connection, between its reads
        unsafe { core::mem::replace(&mut *self.bytes.get(), with) }
    }
}
