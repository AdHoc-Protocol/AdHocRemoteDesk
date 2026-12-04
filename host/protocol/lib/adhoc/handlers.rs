// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Connection event handlers and atomically replaceable handler objects.
//!
//! [`Handlers`] stores `Copy` entries, typically function pointers, and dispatches them under a
//! read lock - an empty list (the common case: an event nobody listens to) with one plain load, no
//! lock. Callbacks must not change that same list during dispatch. [`Handler`] publishes an
//! `Arc`-owned object while keeping replaced objects alive for outstanding readers.

use crate::lib::adhoc::sys::RwLock;
use alloc::{boxed::Box, vec::Vec};

pub struct Handlers<F: Copy> {
    /// None until the first handler is added: the static of an event nobody listens to is all zero ( `.bss`, no copy of it in
    /// the flash of a microcontroller ) and three words, not five.
    list: RwLock<Option<Box<Vec<F>>>>,
    /// The handlers in `list`, written under its write lock: an event of none takes no lock - the
    /// lock is an atomic write to a line every thread shares.
    n: core::sync::atomic::AtomicUsize,
}

impl<F: Copy> Handlers<F> {
    pub const fn new() -> Self {
        Self {
            list: crate::lib::adhoc::sys::RwLock::new(None),
            n: core::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn add(&self, f: F) {
        let mut l = self.list.write();
        let l = l.get_or_insert_with(Box::default);
        l.push(f);
        self.n.store(l.len(), core::sync::atomic::Ordering::Relaxed);
    }

    /// Removes the first handler equal to `f`: true - it was there.
    pub fn remove(&self, f: F) -> bool
    where
        F: PartialEq,
    {
        let mut l = self.list.write();
        let Some(l) = l.as_mut() else { return false };
        match l.iter().position(|x| *x == f) {
            Some(i) => {
                l.remove(i);
                self.n.store(l.len(), core::sync::atomic::Ordering::Relaxed);
                true
            }
            None => false,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.n.load(core::sync::atomic::Ordering::Relaxed) == 0
    }

    /// Calls `call` with each handler, in the order they were added. A handler must not add or
    /// remove handlers of the same event: the list is read-locked meanwhile.
    #[inline]
    pub fn each(&self, mut call: impl FnMut(F)) {
        // a handler added on another thread meanwhile hears the next event: the order of the two is
        // not given anyway
        if self.n.load(core::sync::atomic::Ordering::Relaxed) == 0 {
            return;
        }
        if let Some(l) = self.list.read().as_deref() {
            for &f in l.iter() {
                call(f);
            }
        }
    }
}

impl<F: Copy> Default for Handlers<F> {
    fn default() -> Self {
        Self::new()
    }
}

/// Atomically replaceable handler shared by connection users.
///
/// Reads borrow the current handler without locking or cloning its `Arc`. Replaced handlers remain
/// owned by the cell until it is dropped, keeping outstanding borrows valid. Setting the same
/// object again does not retain another copy.
pub struct Handler<H: ?Sized> {
    /// The handler now: null - none.
    cur: core::sync::atomic::AtomicPtr<Kept<H>>,
    /// Every handler set, the newest first: they go with the cell - one allocation each. Writers take this lock. Null - none: the
    /// cell is all zero.
    kept: crate::lib::adhoc::sys::Mutex<*mut Kept<H>>,
}

/// A handler set, and the one set before it.
struct Kept<H: ?Sized> {
    h: alloc::sync::Arc<H>,
    next: *mut Kept<H>,
}

// SAFETY: the cell owns what it kept, as a `Vec<Arc<H>>` would
unsafe impl<H: ?Sized + Send + Sync> Send for Handler<H> {}
unsafe impl<H: ?Sized + Send + Sync> Sync for Handler<H> {}

impl<H: ?Sized> Handler<H> {
    pub const fn new() -> Self {
        Self {
            cur: core::sync::atomic::AtomicPtr::new(core::ptr::null_mut()),
            kept: crate::lib::adhoc::sys::Mutex::new(core::ptr::null_mut()),
        }
    }

    /// Sets `h` (`None` - no handler) and returns the one it replaces: a handler that wraps the one
    /// before keeps it and passes the events on.
    pub fn exchange(&self, h: Option<alloc::sync::Arc<H>>) -> Option<alloc::sync::Arc<H>> {
        let mut kept = self.kept.lock();
        let old = self.cur.load(core::sync::atomic::Ordering::Acquire);
        // SAFETY: what `cur` points at is kept in `kept`
        let before = (!old.is_null()).then(|| unsafe { &(*old).h }.clone());
        let p = match h {
            Some(h) => {
                let mut k = *kept;
                // SAFETY: the nodes of `kept`, under its lock
                while !k.is_null() && !core::ptr::addr_eq(alloc::sync::Arc::as_ptr(unsafe { &(*k).h }), alloc::sync::Arc::as_ptr(&h)) {
                    k = unsafe { (*k).next };
                }
                if k.is_null() {
                    k = Box::into_raw(Box::new(Kept { h, next: *kept }));
                    *kept = k;
                } // set before: kept already
                k
            }
            None => core::ptr::null_mut(),
        };
        self.cur.store(p, core::sync::atomic::Ordering::Release);
        before
    }

    /// The handler now, if any.
    #[inline(always)]
    pub fn get(&self) -> Option<&H> {
        let p = self.cur.load(core::sync::atomic::Ordering::Acquire);
        // SAFETY: what `cur` points at is kept in `kept` as long as the cell is
        (!p.is_null()).then(|| &**unsafe { &(*p).h })
    }

    /// The handler now, if any, shared: for one that outlives the read (a count of references
    /// more).
    #[inline]
    pub fn get_arc(&self) -> Option<alloc::sync::Arc<H>> {
        let p = self.cur.load(core::sync::atomic::Ordering::Acquire);
        // SAFETY: as `get`
        (!p.is_null()).then(|| unsafe { &(*p).h }.clone())
    }
}

/// Every handler kept goes with the cell.
impl<H: ?Sized> Drop for Handler<H> {
    fn drop(&mut self) {
        let mut k = *self.kept.get_mut();
        while !k.is_null() {
            // SAFETY: `exchange` made it, nothing else frees it
            let b = unsafe { Box::from_raw(k) };
            k = b.next;
        }
    }
}

impl<H: ?Sized> Default for Handler<H> {
    fn default() -> Self {
        Self::new()
    }
}
