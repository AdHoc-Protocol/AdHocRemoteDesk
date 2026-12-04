// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Packet broadcast over an immutable snapshot of subscribers.
//!
//! [`Broadcaster`] replaces the subscriber array on subscription changes. Each broadcast holds one
//! `arc_swap` snapshot, so callbacks may change subscriptions without changing the current
//! traversal. Captured packet references are reserved in one atomic operation and released by each
//! subscriber after transmission.
//!
//! Optional: use it at your discretion. A description declares no broadcast, and the generated code
//! never starts one. If your code must send one received pack to many connections, use the
//! [`Broadcaster`]. If it does not, do not use it.

use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::lib::adhoc::connection::receiver::bytes_copy::Capture;
use crate::lib::adhoc::connection::transmitter::{BytesSrc, Tx};

/// A connection a broadcast goes to: the generated connection.
pub trait Subscriber: Send + Sync {
    /// Queues the captured pack: `false` - refused (the queue is full, the connection closes).
    fn put_captured(&self, src: Capture) -> bool;
    /// The connection is open: one that refused and is closed is unsubscribed.
    fn is_open(&self) -> bool;
}

/// One pack to many connections: the subscribers, the broadcast.
pub struct Broadcaster<D: Subscriber> {
    /// Never changed in place: a change publishes a new array.
    subscribers: crate::lib::adhoc::sys::arc_swap::ArcSwap<Vec<Arc<D>>>,
    /// How many there are: what a received pack looks at to know whether to capture itself, one
    /// load.
    len: core::sync::atomic::AtomicUsize,
    /// The changes one at a time: no code of the application runs under it.
    writers: crate::lib::adhoc::sys::Mutex<()>,
}

impl<D: Subscriber> Default for Broadcaster<D> {
    fn default() -> Self {
        Self {
            subscribers: crate::lib::adhoc::sys::arc_swap::ArcSwap::from_pointee(Vec::new()),
            len: core::sync::atomic::AtomicUsize::new(0),
            writers: crate::lib::adhoc::sys::Mutex::new(()),
        }
    }
}

impl<D: Subscriber> Broadcaster<D> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The subscribers at this moment: a snapshot.
    #[inline]
    pub fn subscribers(&self) -> Arc<Vec<Arc<D>>> {
        self.subscribers.load_full()
    }

    #[inline]
    pub fn count(&self) -> usize {
        self.len.load(core::sync::atomic::Ordering::Acquire)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// A new array of subscribers in place of the one before; the lock of the writers is held.
    #[inline]
    fn publish(&self, now: Vec<Arc<D>>) {
        self.len.store(now.len(), core::sync::atomic::Ordering::Release);
        self.subscribers.store(Arc::new(now));
    }

    /// Drops every subscriber.
    pub fn reset(&self) {
        let _w = self.writers.lock();
        self.publish(Vec::new());
    }

    /// Adds a subscriber. `false` - it is subscribed already.
    pub fn subscribe(&self, dst: &Arc<D>) -> bool {
        let _w = self.writers.lock();
        let s = self.subscribers.load();
        if s.iter().any(|d| Arc::ptr_eq(d, dst)) {
            return false;
        }
        let mut now = Vec::with_capacity(s.len() + 1);
        now.extend(s.iter().cloned());
        now.push(dst.clone());
        drop(s);
        self.publish(now);
        true
    }

    /// Removes a subscriber. `false` - it is not subscribed.
    pub fn unsubscribe(&self, dst: &Arc<D>) -> bool {
        self.remove_where(|d| Arc::ptr_eq(d, dst)) != 0
    }

    /// Removes every subscriber `which` accepts: how many. `which` runs under no lock - it may
    /// change the subscriptions itself -, so a change that came meanwhile has it asked again, about
    /// the subscribers of then.
    pub fn remove_where(&self, mut which: impl FnMut(&Arc<D>) -> bool) -> usize {
        loop {
            let s = self.subscribers.load_full();
            let keep: Vec<Arc<D>> = s.iter().filter(|d| !which(d)).cloned().collect();
            let gone = s.len() - keep.len();
            if gone == 0 {
                return 0;
            }
            let _w = self.writers.lock();
            if Arc::ptr_eq(&self.subscribers.load(), &s) {
                self.publish(keep);
                return gone;
            }
        }
    }

    /// In the region `OnReceiving`: the pack `id` is captured when there is anyone to broadcast it
    /// to.
    #[inline]
    pub fn prepare(&self, src: &mut crate::lib::adhoc::connection::receiver::Rx<'_>, id: u32) {
        if !self.is_empty() {
            src.capture(id);
        }
    }

    /// In the region `OnReceived`: the pack captured is broadcast, the reference of the capture
    /// given back.
    #[inline]
    pub fn broadcast_received(&self, st: &mut crate::lib::adhoc::connection::receiver::RxState) {
        if let Some(c) = st.take_capture() {
            self.broadcast(&c);
        }
    }

    /// `src` to every subscriber of this moment; the caller keeps its own reference. One atomic
    /// step takes the references of all of them; a subscriber that refuses gives its own back. One
    /// that refused and is closed is unsubscribed after the walk; one whose queue is full stays.
    /// One that panics is unsubscribed too: the trouble of one subscriber is not that of the
    /// others, nor of the connection that received the pack.
    pub fn broadcast(&self, src: &Capture) {
        if self.is_empty() {
            return;
        }
        let all = self.subscribers.load(); // no write to shared memory: a broadcast from many threads at once does not contend
        if all.is_empty() {
            return;
        }
        let mut gone: Vec<&Arc<D>> = Vec::new();
        for (d, share) in all.iter().zip(src.share(all.len())) {
            // the share is moved in: dropped as the panic unwinds, it gives its reference back
            match crate::lib::adhoc::sys::catch_unwind(|| d.put_captured(share)) {
                Ok(true) => {}
                Ok(false) if d.is_open() => {}
                _ => gone.push(d),
            }
        }
        for d in gone {
            self.unsubscribe(d);
        }
    }
}
