// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Reentrant spin lock with process-unique thread ownership tags.
//!
//! The owning thread may acquire the lock recursively. Other threads use compare-and-swap and spin
//! until ownership is released. The connection [`group`](crate::lib::adhoc::connection::group)
//! lists use this lock to allow membership changes during callbacks.

use core::marker::PhantomData;
use core::sync::atomic::{AtomicU32, Ordering};
use crate::lib::adhoc::sys::AtomicU64;




// FastReentrantSpinLock

/// Spin lock with recursive acquisition by its owning thread.
///
/// Ownership uses a process-unique thread-local tag. Each acquisition increments the depth; the
/// matching outermost release makes the lock available to other threads.
pub struct FastReentrantSpinLock {
    owner: AtomicU64, // 0 = free, else the owning thread's tag
    locks: AtomicU32, // reentrancy depth; touched by the owner only
}

impl Default for FastReentrantSpinLock {
    fn default() -> Self {
        Self::new()
    }
}

static NEXT_THREAD_TAG: AtomicU64 = AtomicU64::new(1);

fn current_thread_tag() -> u64 {
    crate::lib::adhoc::sys::thread_local! {
        static TAG: u64 = NEXT_THREAD_TAG.fetch_add(1, Ordering::Relaxed);
    }
    TAG.with(|t| *t)
}

impl FastReentrantSpinLock {
    pub fn new() -> Self {
        Self {
            owner: AtomicU64::new(0),
            locks: AtomicU32::new(0),
        }
    }

    /// Acquires the lock, spinning until it is held by the calling thread. Re-acquisition by the
    /// current owner just bumps the reentrancy count.
    pub fn acquire(&self) {
        let th = current_thread_tag();
        if self.owner.load(Ordering::Acquire) == th {
            self.locks.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self.owner.compare_exchange(0, th, Ordering::Acquire, Ordering::Relaxed).is_err() {
            self.contended(th);
        }
        self.locks.store(1, Ordering::Relaxed);
    }

    /// The lock is held: a holder keeps it for a few instructions, so the wait is spun - read
    /// before tried, with a pause that doubles between the tries, so a release is not rushed by
    /// every waiter at once - and then yields the processor: a holder the scheduler took off it
    /// gets it back.
    #[cold]
    fn contended(&self, th: u64) {
        let mut round = 0u32;
        loop {
            backoff(&mut round);
            if self.owner.load(Ordering::Relaxed) == 0 && self.owner.compare_exchange_weak(0, th, Ordering::Acquire, Ordering::Relaxed).is_ok() {
                return;
            }
        }
    }

    /// Releases one level of the lock held by the calling thread; the lock is freed when the
    /// outermost release matches the first acquire. A non-owner releases nothing.
    pub fn release(&self) {
        if self.owner.load(Ordering::Acquire) != current_thread_tag() {
            return;
        }
        if 1 < self.locks.fetch_sub(1, Ordering::Relaxed) {
            return; // still held by an outer acquire
        }
        self.owner.store(0, Ordering::Release);
    }

    /// Acquire and return an RAII guard.
    pub fn lock(&self) -> SpinGuard<'_> {
        self.acquire();
        SpinGuard(self, PhantomData)
    }
}

/// RAII guard of [`FastReentrantSpinLock::lock`], released on its acquiring thread.
/// The guard cannot be sent or shared between threads.
pub struct SpinGuard<'a>(&'a FastReentrantSpinLock, PhantomData<*mut ()>);

impl Drop for SpinGuard<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}

/// One wait of a spin on a word another thread frees: the pause of the core 1, 2, 4 ... 64 times, then the processor to the OS nine
/// times, then a sleep of a millisecond. A yield gives the core to no lower priority (`vTaskDelay(0)` of FreeRTOS): a holder of a
/// lower one runs only in the sleep, a bare pause or yield there spins forever. As the lock of the runtime of Go: spin, yield, sleep.
/// `round` starts at 0 for each wait.
#[inline(never)]
pub fn backoff(round: &mut u32) {
    if *round < 7 {
        for _ in 0..1u32 << *round {
            core::hint::spin_loop();
        }
        *round += 1;
    } else if *round < 16 {
        *round += 1;
        crate::lib::adhoc::sys::thread::yield_now();
    } else {
        crate::lib::adhoc::sys::thread::sleep(core::time::Duration::from_millis(1));
    }
}
