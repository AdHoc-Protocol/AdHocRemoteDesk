// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! What the core of the protocol takes of the platform, in one place: its locks, its once-made values, its errors of input and
//! output, its threads and time, its printing, its clock. The core names none of them but here. The network ( `engine` ) puts its
//! own clock in as it starts; a transport of its own ( a microcontroller: SysTick ) puts in its own by [`set_clock`].
//!
//! Two platforms, by the target: one with an OS - std, `parking_lot`, `arc_swap` -, and one with none ( `target_os = "none"`:
//! a microcontroller ) - `core` and `alloc` alone, nothing of another crate. There the crate of the program is `#![no_std]` with
//! `extern crate alloc;`, a `#[global_allocator]` and a `#[panic_handler]`; its code runs the connections in one context at a time
//! ( the locks below spin, they do not mask interrupts ), and puts in its clock ( [`set_clock`] ) and, to see what the core
//! reports, its printing ( [`set_print`] ).

#[cfg(not(target_os = "none"))]
pub use parking_lot::{Mutex, RwLock};
#[cfg(not(target_os = "none"))]
pub use std::sync::{LazyLock, OnceLock};
#[cfg(not(target_os = "none"))]
pub(crate) use ::arc_swap;
#[cfg(not(target_os = "none"))]
pub use std::{io, time};
#[cfg(not(target_os = "none"))]
pub(crate) use std::{backtrace, thread};
#[cfg(not(target_os = "none"))]
pub(crate) use std::{eprintln, is_x86_feature_detected, println, thread_local};
/// `is_aarch64_feature_detected!` is `std::arch`'s, not `core::arch`'s ( and not at the root of `std`, as `is_x86_feature_detected!` is ).
#[cfg(all(not(target_os = "none"), target_arch = "aarch64"))]
pub(crate) use std::arch::is_aarch64_feature_detected;

#[cfg(target_os = "none")]
pub use bare::{LazyLock, Mutex, MutexGuard, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};
#[cfg(target_os = "none")]
pub use bare::{io, time};
#[cfg(target_os = "none")]
pub(crate) use bare::{arc_swap, backtrace, thread};

use core::sync::atomic::{AtomicPtr, Ordering};

/// The atomics of 64 bits of lib and of the generated code: the target's own, or where it has none ( ESP32-C3, Cortex-M, 32-bit
/// MIPS ) the calls of 64 bits of the C of the platform ( libatomic: ESP-IDF makes each a critical section ) - C and C++ of the
/// same target get theirs so -, and with no OS ( `target_os = "none"` ) the value under the lock of the platform.
#[cfg(target_has_atomic = "64")]
pub use core::sync::atomic::{AtomicI64, AtomicU64};

#[cfg(not(target_has_atomic = "64"))]
pub use atomic64::{AtomicI64, AtomicU64};

#[cfg(not(target_has_atomic = "64"))]
mod atomic64 {
    use core::cell::UnsafeCell;
    use core::sync::atomic::Ordering;

    /// The calls of libatomic ( the ABI of GCC ): the order is the strongest, an emulation keeps none weaker.
    #[cfg(not(target_os = "none"))]
    mod raw {
        const SEQ_CST: i32 = 5;
        unsafe extern "C" {
            fn __atomic_load_8(ptr: *const u64, order: i32) -> u64;
            fn __atomic_store_8(ptr: *mut u64, value: u64, order: i32);
            fn __atomic_exchange_8(ptr: *mut u64, value: u64, order: i32) -> u64;
            fn __atomic_compare_exchange_8(ptr: *mut u64, expected: *mut u64, desired: u64, weak: bool, success: i32, failure: i32) -> bool;
            fn __atomic_fetch_add_8(ptr: *mut u64, value: u64, order: i32) -> u64;
            fn __atomic_fetch_sub_8(ptr: *mut u64, value: u64, order: i32) -> u64;
            fn __atomic_fetch_and_8(ptr: *mut u64, value: u64, order: i32) -> u64;
            fn __atomic_fetch_or_8(ptr: *mut u64, value: u64, order: i32) -> u64;
            fn __atomic_fetch_xor_8(ptr: *mut u64, value: u64, order: i32) -> u64;
        }
        pub(super) unsafe fn load(p: *mut u64) -> u64 {
            unsafe { __atomic_load_8(p, SEQ_CST) }
        }
        pub(super) unsafe fn store(p: *mut u64, v: u64) {
            unsafe { __atomic_store_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn swap(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_exchange_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn cas(p: *mut u64, current: u64, new: u64) -> Result<u64, u64> {
            let mut seen = current;
            if unsafe { __atomic_compare_exchange_8(p, &mut seen, new, false, SEQ_CST, SEQ_CST) } { Ok(current) } else { Err(seen) }
        }
        pub(super) unsafe fn add(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_fetch_add_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn sub(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_fetch_sub_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn and(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_fetch_and_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn or(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_fetch_or_8(p, v, SEQ_CST) }
        }
        pub(super) unsafe fn xor(p: *mut u64, v: u64) -> u64 {
            unsafe { __atomic_fetch_xor_8(p, v, SEQ_CST) }
        }
    }

    /// No OS: one lock of the platform for all of them, held for a read or a write.
    #[cfg(target_os = "none")]
    mod raw {
        use super::super::Mutex;
        static LOCK: Mutex<()> = Mutex::new(());
        fn with<R>(f: impl FnOnce() -> R) -> R {
            let _held = LOCK.lock();
            f()
        }
        pub(super) unsafe fn load(p: *mut u64) -> u64 {
            with(|| unsafe { p.read() })
        }
        pub(super) unsafe fn store(p: *mut u64, v: u64) {
            with(|| unsafe { p.write(v) })
        }
        pub(super) unsafe fn swap(p: *mut u64, v: u64) -> u64 {
            with(|| unsafe { p.replace(v) })
        }
        pub(super) unsafe fn cas(p: *mut u64, current: u64, new: u64) -> Result<u64, u64> {
            with(|| unsafe {
                let seen = p.read();
                if seen == current {
                    p.write(new);
                    Ok(seen)
                } else {
                    Err(seen)
                }
            })
        }
        unsafe fn rmw(p: *mut u64, f: impl FnOnce(u64) -> u64) -> u64 {
            with(|| unsafe {
                let seen = p.read();
                p.write(f(seen));
                seen
            })
        }
        pub(super) unsafe fn add(p: *mut u64, v: u64) -> u64 {
            unsafe { rmw(p, |x| x.wrapping_add(v)) }
        }
        pub(super) unsafe fn sub(p: *mut u64, v: u64) -> u64 {
            unsafe { rmw(p, |x| x.wrapping_sub(v)) }
        }
        pub(super) unsafe fn and(p: *mut u64, v: u64) -> u64 {
            unsafe { rmw(p, |x| x & v) }
        }
        pub(super) unsafe fn or(p: *mut u64, v: u64) -> u64 {
            unsafe { rmw(p, |x| x | v) }
        }
        pub(super) unsafe fn xor(p: *mut u64, v: u64) -> u64 {
            unsafe { rmw(p, |x| x ^ v) }
        }
    }

    macro_rules! atomic64 {
        ($name:ident, $t:ty) => {
            /// The atomic of 64 bits of `core`, the same calls.
            #[repr(C, align(8))]
            pub struct $name(UnsafeCell<u64>);

            unsafe impl Sync for $name {}
            unsafe impl Send for $name {}

            impl $name {
                pub const fn new(value: $t) -> Self {
                    Self(UnsafeCell::new(value as u64))
                }
                pub fn load(&self, _: Ordering) -> $t {
                    unsafe { raw::load(self.0.get()) as $t }
                }
                pub fn store(&self, value: $t, _: Ordering) {
                    unsafe { raw::store(self.0.get(), value as u64) }
                }
                pub fn swap(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::swap(self.0.get(), value as u64) as $t }
                }
                pub fn compare_exchange(&self, current: $t, new: $t, _: Ordering, _: Ordering) -> Result<$t, $t> {
                    match unsafe { raw::cas(self.0.get(), current as u64, new as u64) } {
                        Ok(v) => Ok(v as $t),
                        Err(v) => Err(v as $t),
                    }
                }
                pub fn compare_exchange_weak(&self, current: $t, new: $t, success: Ordering, failure: Ordering) -> Result<$t, $t> {
                    self.compare_exchange(current, new, success, failure)
                }
                pub fn fetch_add(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::add(self.0.get(), value as u64) as $t }
                }
                pub fn fetch_sub(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::sub(self.0.get(), value as u64) as $t }
                }
                pub fn fetch_and(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::and(self.0.get(), value as u64) as $t }
                }
                pub fn fetch_or(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::or(self.0.get(), value as u64) as $t }
                }
                pub fn fetch_xor(&self, value: $t, _: Ordering) -> $t {
                    unsafe { raw::xor(self.0.get(), value as u64) as $t }
                }
                pub fn fetch_update<F: FnMut($t) -> Option<$t>>(&self, set: Ordering, fetch: Ordering, mut f: F) -> Result<$t, $t> {
                    let mut seen = self.load(fetch);
                    while let Some(next) = f(seen) {
                        match self.compare_exchange(seen, next, set, fetch) {
                            Ok(v) => return Ok(v),
                            Err(v) => seen = v,
                        }
                    }
                    Err(seen)
                }
                pub fn try_update(&self, set: Ordering, fetch: Ordering, f: impl FnMut($t) -> Option<$t>) -> Result<$t, $t> {
                    self.fetch_update(set, fetch, f)
                }
                pub fn update(&self, set: Ordering, fetch: Ordering, mut f: impl FnMut($t) -> $t) -> $t {
                    match self.fetch_update(set, fetch, |x| Some(f(x))) {
                        Ok(v) | Err(v) => v,
                    }
                }
                pub fn fetch_max(&self, value: $t, order: Ordering) -> $t {
                    match self.fetch_update(order, order, |x| if value > x { Some(value) } else { None }) {
                        Ok(v) | Err(v) => v,
                    }
                }
                pub fn fetch_min(&self, value: $t, order: Ordering) -> $t {
                    match self.fetch_update(order, order, |x| if value < x { Some(value) } else { None }) {
                        Ok(v) | Err(v) => v,
                    }
                }
                pub fn get_mut(&mut self) -> &mut $t {
                    unsafe { &mut *(self.0.get() as *mut $t) }
                }
                pub fn into_inner(self) -> $t {
                    self.0.into_inner() as $t
                }
                pub const fn as_ptr(&self) -> *mut $t {
                    self.0.get() as *mut $t
                }
            }

            impl Default for $name {
                fn default() -> Self {
                    Self::new(0)
                }
            }

            impl core::fmt::Debug for $name {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    core::fmt::Debug::fmt(&self.load(Ordering::SeqCst), f)
                }
            }
        };
    }

    atomic64!(AtomicU64, u64);
    atomic64!(AtomicI64, i64);
}

/// The clock the core reads: null - the monotonic clock of the process ( [`process_nanos`] ).
static CLOCK: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// Puts in the clock of the connections: nanoseconds, monotonic. Before the first connection.
pub fn set_clock(now: fn() -> i64) {
    CLOCK.store(now as *mut (), Ordering::Release);
}

/// The clock of the connections now, nanoseconds: read once a receive or a transmit call, never a byte.
#[inline]
pub(crate) fn now_nanos() -> i64 {
    let f = CLOCK.load(Ordering::Acquire);
    if f.is_null() {
        return process_nanos();
    }
    // SAFETY: only `set_clock` stores here, a `fn() -> i64`
    unsafe { core::mem::transmute::<*mut (), fn() -> i64>(f)() }
}

/// Bytes a second: `bytes` given or taken in `nanos` of the clock ( 10 ms at least ). In the word of the target - no 128 bits, no
/// division wider than the word ( a 32-bit microcontroller divides a word in one instruction, 64 bits by a call ). Exact on 64
/// bits below 4 s and 2^34 bytes; on 32 bits to a few parts in ten thousand and a few bytes a second. A speed above the word is the
/// word's most.
#[inline]
pub(crate) fn per_second(bytes: i64, nanos: i64) -> isize {
    // the clock in units of 2^SHIFT ns and a second in them: a count of bytes takes the bits RATE leaves free of the word
    const SHIFT: u32 = if usize::BITS < 64 { 12 } else { 0 };
    const RATE: usize = (1_000_000_000u64 >> SHIFT) as usize;
    const ROOM: u32 = RATE.leading_zeros();
    let mut t = ((nanos as u64) >> SHIFT).max(1);
    let mut d = bytes.max(0) as u64;
    let u = (u64::BITS - t.leading_zeros()).saturating_sub(usize::BITS / 2); // a long time: both in coarser units, the time half a word
    t >>= u;
    d >>= u;
    let s = (u64::BITS - d.leading_zeros()).saturating_sub(ROOM); // the low bits of a count too big to multiply
    let v = (d >> s) as usize * RATE / t as usize;
    if v == 0 {
        return 0;
    }
    if usize::BITS <= s || (isize::MAX as usize >> s) < v {
        return isize::MAX;
    }
    (v << s) as isize
}

/// Nanoseconds from the first reading in this process.
#[cfg(not(target_os = "none"))]
pub fn process_nanos() -> i64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_nanos() as i64
}

/// No clock of its own where there is no OS: 0 until the program puts its own in ( [`set_clock`] ).
#[cfg(target_os = "none")]
pub fn process_nanos() -> i64 {
    0
}

/// Runs `f`; a panic in it is `Err` where a panic unwinds ( `panic = "unwind"` ), and ends the program where it aborts - no catch
/// is built then.
#[inline(always)]
pub(crate) fn catch_unwind<R>(f: impl FnOnce() -> R) -> Result<R, ()> {
    #[cfg(panic = "unwind")]
    {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| ())
    }
    #[cfg(not(panic = "unwind"))]
    {
        Ok(f())
    }
}

// ================================================================================================ a target with no OS ( no std )

/// Where the core prints where there is no OS - a failure with no handler of its own, an error of a receive: one line, with no
/// end of line. Null - nowhere.
#[cfg(target_os = "none")]
static PRINT: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// Puts in where the core prints where there is no OS ( a UART, RTT, semihosting ): `print` is given one line, with no end of
/// line. Until then nothing is printed.
#[cfg(target_os = "none")]
pub fn set_print(print: fn(core::fmt::Arguments<'_>)) {
    PRINT.store(print as *mut (), Ordering::Release);
}

/// A line of the core to the printing the program put in ( [`set_print`] ).
#[cfg(target_os = "none")]
#[doc(hidden)]
pub fn print(line: core::fmt::Arguments<'_>) {
    let f = PRINT.load(Ordering::Acquire);
    if !f.is_null() {
        // SAFETY: only `set_print` stores here, a `fn(Arguments)`
        unsafe { core::mem::transmute::<*mut (), fn(core::fmt::Arguments<'_>)>(f)(line) }
    }
}

/// `println!` and `eprintln!` of the core where there is no OS: [`print`].
#[cfg(target_os = "none")]
macro_rules! print_ {
    ($($t:tt)*) => {
        $crate::lib::adhoc::sys::print(core::format_args!($($t)*))
    };
}

/// `is_x86_feature_detected!` where there is no OS: what the target is built for, nothing is asked at run time.
#[cfg(target_os = "none")]
macro_rules! x86_feature_ {
    ($f:tt) => {
        cfg!(target_feature = $f)
    };
}

#[cfg(target_os = "none")]
pub(crate) use {print_ as println, print_ as eprintln, x86_feature_ as is_x86_feature_detected};

/// `is_aarch64_feature_detected!` where there is no OS: what the target is built for, nothing is asked at run time.
#[cfg(all(target_os = "none", target_arch = "aarch64"))]
macro_rules! aarch64_feature_ {
    ($f:tt) => {
        cfg!(target_feature = $f)
    };
}

#[cfg(all(target_os = "none", target_arch = "aarch64"))]
pub(crate) use aarch64_feature_ as is_aarch64_feature_detected;

/// What the core takes of std, made of `core` and `alloc` where there is no OS.
#[cfg(target_os = "none")]
mod bare {
    use alloc::boxed::Box;
    use alloc::string::String;
    use alloc::sync::Arc;
    use core::cell::UnsafeCell;
    use core::mem::MaybeUninit;
    use core::ops::{Deref, DerefMut};
    use core::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

    /// A lock that spins: one context at a time takes it, the other waits on it ( `parking_lot::Mutex` as the core takes it ).
    pub struct Mutex<T: ?Sized> {
        locked: AtomicBool,
        value: UnsafeCell<T>,
    }

    unsafe impl<T: ?Sized + Send> Send for Mutex<T> {}
    unsafe impl<T: ?Sized + Send> Sync for Mutex<T> {}

    pub struct MutexGuard<'a, T: ?Sized>(&'a Mutex<T>);

    impl<T> Mutex<T> {
        pub const fn new(value: T) -> Self {
            Self { locked: AtomicBool::new(false), value: UnsafeCell::new(value) }
        }

        pub fn into_inner(self) -> T {
            self.value.into_inner()
        }
    }

    impl<T: ?Sized> Mutex<T> {
        #[inline]
        pub fn lock(&self) -> MutexGuard<'_, T> {
            lock(&self.locked);
            MutexGuard(self)
        }

        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
            self.locked.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).ok().map(|_| MutexGuard(self))
        }

        pub fn get_mut(&mut self) -> &mut T {
            self.value.get_mut()
        }
    }

    impl<T: Default> Default for Mutex<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T: ?Sized> Deref for MutexGuard<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            // SAFETY: the guard holds the lock
            unsafe { &*self.0.value.get() }
        }
    }

    impl<T: ?Sized> DerefMut for MutexGuard<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            // SAFETY: the guard holds the lock
            unsafe { &mut *self.0.value.get() }
        }
    }

    impl<T: ?Sized> Drop for MutexGuard<'_, T> {
        fn drop(&mut self) {
            self.0.locked.store(false, Ordering::Release);
        }
    }

    /// The spin of [`Mutex::lock`]: not generic, one copy in the flash for every lock.
    #[inline(never)]
    fn lock(locked: &AtomicBool) {
        while locked.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            while locked.load(Ordering::Relaxed) {
                core::hint::spin_loop();
            }
        }
    }

    /// Readers together or one writer, spinning ( `parking_lot::RwLock` as the core takes it ).
    pub struct RwLock<T: ?Sized> {
        /// The readers in, or [`WRITER`].
        state: AtomicUsize,
        value: UnsafeCell<T>,
    }

    const WRITER: usize = usize::MAX;

    unsafe impl<T: ?Sized + Send> Send for RwLock<T> {}
    unsafe impl<T: ?Sized + Send + Sync> Sync for RwLock<T> {}

    pub struct RwLockReadGuard<'a, T: ?Sized>(&'a RwLock<T>);
    pub struct RwLockWriteGuard<'a, T: ?Sized>(&'a RwLock<T>);

    impl<T> RwLock<T> {
        pub const fn new(value: T) -> Self {
            Self { state: AtomicUsize::new(0), value: UnsafeCell::new(value) }
        }
    }

    impl<T: ?Sized> RwLock<T> {
        #[inline]
        pub fn read(&self) -> RwLockReadGuard<'_, T> {
            read(&self.state);
            RwLockReadGuard(self)
        }

        #[inline]
        pub fn write(&self) -> RwLockWriteGuard<'_, T> {
            write(&self.state);
            RwLockWriteGuard(self)
        }

        pub fn get_mut(&mut self) -> &mut T {
            self.value.get_mut()
        }
    }

    /// The spins and the release of a reader of [`RwLock`]: not generic, one copy in the flash for every lock.
    #[inline(never)]
    fn read(state: &AtomicUsize) {
        loop {
            let s = state.load(Ordering::Relaxed);
            if s < WRITER - 1 && state.compare_exchange_weak(s, s + 1, Ordering::Acquire, Ordering::Relaxed).is_ok() {
                return;
            }
            core::hint::spin_loop();
        }
    }

    #[inline(never)]
    fn read_end(state: &AtomicUsize) {
        state.fetch_sub(1, Ordering::Release);
    }

    #[inline(never)]
    fn write(state: &AtomicUsize) {
        while state.compare_exchange_weak(0, WRITER, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
    }

    impl<T: Default> Default for RwLock<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T: ?Sized> Deref for RwLockReadGuard<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            // SAFETY: a reader holds the lock
            unsafe { &*self.0.value.get() }
        }
    }

    impl<T: ?Sized> Drop for RwLockReadGuard<'_, T> {
        #[inline]
        fn drop(&mut self) {
            read_end(&self.0.state);
        }
    }

    impl<T: ?Sized> Deref for RwLockWriteGuard<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            // SAFETY: the writer holds the lock
            unsafe { &*self.0.value.get() }
        }
    }

    impl<T: ?Sized> DerefMut for RwLockWriteGuard<'_, T> {
        fn deref_mut(&mut self) -> &mut T {
            // SAFETY: the writer holds the lock
            unsafe { &mut *self.0.value.get() }
        }
    }

    impl<T: ?Sized> Drop for RwLockWriteGuard<'_, T> {
        fn drop(&mut self) {
            self.0.state.store(0, Ordering::Release);
        }
    }

    /// A value set once ( `std::sync::OnceLock` as the core takes it ).
    pub struct OnceLock<T> {
        /// 0 - empty, 1 - being made, 2 - set.
        state: AtomicU8,
        value: UnsafeCell<MaybeUninit<T>>,
    }

    unsafe impl<T: Send> Send for OnceLock<T> {}
    unsafe impl<T: Send + Sync> Sync for OnceLock<T> {}

    impl<T> OnceLock<T> {
        pub const fn new() -> Self {
            Self { state: AtomicU8::new(0), value: UnsafeCell::new(MaybeUninit::uninit()) }
        }

        pub fn get(&self) -> Option<&T> {
            // SAFETY: set: written before the state, never again
            (self.state.load(Ordering::Acquire) == 2).then(|| unsafe { (*self.value.get()).assume_init_ref() })
        }

        pub fn get_or_init(&self, make: impl FnOnce() -> T) -> &T {
            if let Some(v) = self.get() {
                return v;
            }
            let mut make = Some(make);
            loop {
                match self.state.compare_exchange(0, 1, Ordering::Acquire, Ordering::Acquire) {
                    Ok(_) => {
                        // SAFETY: this context alone makes it
                        unsafe { (*self.value.get()).write((make.take().unwrap())()) };
                        self.state.store(2, Ordering::Release);
                    }
                    Err(1) => core::hint::spin_loop(),
                    Err(_) => {}
                }
                if let Some(v) = self.get() {
                    return v;
                }
            }
        }

        pub fn set(&self, value: T) -> Result<(), T> {
            if self.state.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
                return Err(value);
            }
            // SAFETY: this context alone sets it
            unsafe { (*self.value.get()).write(value) };
            self.state.store(2, Ordering::Release);
            Ok(())
        }
    }

    impl<T> Default for OnceLock<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T> Drop for OnceLock<T> {
        fn drop(&mut self) {
            if *self.state.get_mut() == 2 {
                // SAFETY: set
                unsafe { self.value.get_mut().assume_init_drop() }
            }
        }
    }

    /// A value made at its first use ( `std::sync::LazyLock` as the core takes it ).
    pub struct LazyLock<T, F = fn() -> T> {
        once: OnceLock<T>,
        make: UnsafeCell<Option<F>>,
    }

    unsafe impl<T: Send + Sync, F: Send> Sync for LazyLock<T, F> {}

    impl<T, F: FnOnce() -> T> LazyLock<T, F> {
        pub const fn new(make: F) -> Self {
            Self { once: OnceLock::new(), make: UnsafeCell::new(Some(make)) }
        }
    }

    impl<T, F: FnOnce() -> T> Deref for LazyLock<T, F> {
        type Target = T;
        fn deref(&self) -> &T {
            // SAFETY: `make` is taken only inside the `get_or_init` that makes the value, once
            self.once.get_or_init(|| (unsafe { (*self.make.get()).take() }.unwrap())())
        }
    }

    /// The `arc_swap` the core takes: the `Arc` under a lock of readers - loaded by a clone, stored by a swap.
    pub mod arc_swap {
        use super::{Arc, RwLock};

        pub struct ArcSwapAny<T>(RwLock<T>);
        pub type ArcSwap<T> = ArcSwapAny<Arc<T>>;
        pub type ArcSwapOption<T> = ArcSwapAny<Option<Arc<T>>>;

        /// A loaded value: kept while it is read.
        pub struct Guard<T>(T);

        impl<T> core::ops::Deref for Guard<T> {
            type Target = T;
            fn deref(&self) -> &T {
                &self.0
            }
        }

        impl<T: Clone> ArcSwapAny<T> {
            pub const fn new(value: T) -> Self {
                Self(RwLock::new(value))
            }

            pub fn load(&self) -> Guard<T> {
                Guard(self.0.read().clone())
            }

            pub fn load_full(&self) -> T {
                self.0.read().clone()
            }

            pub fn store(&self, value: T) {
                drop(self.swap(value)); // the old one dropped out of the lock
            }

            pub fn swap(&self, value: T) -> T {
                core::mem::replace(&mut *self.0.write(), value)
            }
        }

        impl<T> ArcSwapAny<Arc<T>> {
            pub fn from_pointee(value: T) -> Self {
                Self(RwLock::new(Arc::new(value)))
            }
        }

        impl<T> ArcSwapAny<Option<Arc<T>>> {
            pub const fn empty() -> Self {
                Self(RwLock::new(None))
            }
        }
    }

    /// Errors, reads and writes of bytes ( `std::io` as the core takes it ).
    pub mod io {
        use super::{Box, String};

        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[non_exhaustive]
        pub enum ErrorKind {
            NotFound,
            PermissionDenied,
            ConnectionRefused,
            ConnectionReset,
            ConnectionAborted,
            NotConnected,
            BrokenPipe,
            AlreadyExists,
            WouldBlock,
            InvalidInput,
            InvalidData,
            TimedOut,
            WriteZero,
            Interrupted,
            Unsupported,
            UnexpectedEof,
            OutOfMemory,
            Other,
        }

        /// What failed and what is said of it.
        pub struct Error {
            kind: ErrorKind,
            what: String,
        }

        pub type Result<T> = core::result::Result<T, Error>;

        impl Error {
            pub fn new<E: core::fmt::Display>(kind: ErrorKind, what: E) -> Self {
                Self { kind, what: alloc::format!("{what}") }
            }

            pub fn other<E: core::fmt::Display>(what: E) -> Self {
                Self::new(ErrorKind::Other, what)
            }

            pub fn kind(&self) -> ErrorKind {
                self.kind
            }
        }

        impl From<ErrorKind> for Error {
            fn from(kind: ErrorKind) -> Self {
                Self { kind, what: String::new() }
            }
        }

        impl core::fmt::Display for Error {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                if self.what.is_empty() { write!(f, "{:?}", self.kind) } else { f.write_str(&self.what) }
            }
        }

        /// The kind and the text as they are: a derived one escapes the text, and that takes the tables of Unicode ( ≈ 1.5 KB of
        /// flash, every `core::error::Error` is `Debug` ).
        impl core::fmt::Debug for Error {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, "{:?}: {}", self.kind, self.what)
            }
        }

        impl core::error::Error for Error {}

        pub trait Read {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize>;

            fn read_exact(&mut self, mut buf: &mut [u8]) -> Result<()> {
                while !buf.is_empty() {
                    match self.read(buf) {
                        Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                        Ok(n) => buf = &mut buf[n..],
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            }
        }

        pub trait Write {
            fn write(&mut self, buf: &[u8]) -> Result<usize>;

            fn flush(&mut self) -> Result<()> {
                Ok(())
            }

            fn write_all(&mut self, mut buf: &[u8]) -> Result<()> {
                while !buf.is_empty() {
                    match self.write(buf) {
                        Ok(0) => return Err(ErrorKind::WriteZero.into()),
                        Ok(n) => buf = &buf[n..],
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            }
        }

        impl<R: Read + ?Sized> Read for Box<R> {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
                (**self).read(buf)
            }
        }

        impl<R: Read + ?Sized> Read for &mut R {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
                (**self).read(buf)
            }
        }

        impl<W: Write + ?Sized> Write for Box<W> {
            fn write(&mut self, buf: &[u8]) -> Result<usize> {
                (**self).write(buf)
            }

            fn flush(&mut self) -> Result<()> {
                (**self).flush()
            }
        }

        impl<W: Write + ?Sized> Write for &mut W {
            fn write(&mut self, buf: &[u8]) -> Result<usize> {
                (**self).write(buf)
            }

            fn flush(&mut self) -> Result<()> {
                (**self).flush()
            }
        }

        impl Read for &[u8] {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
                let n = buf.len().min(self.len());
                buf[..n].copy_from_slice(&self[..n]);
                *self = &self[n..];
                Ok(n)
            }
        }

        impl Write for alloc::vec::Vec<u8> {
            fn write(&mut self, buf: &[u8]) -> Result<usize> {
                self.extend_from_slice(buf);
                Ok(buf.len())
            }
        }

        /// Takes every byte and keeps none.
        pub struct Sink;

        pub const fn sink() -> Sink {
            Sink
        }

        impl Write for Sink {
            fn write(&mut self, buf: &[u8]) -> Result<usize> {
                Ok(buf.len())
            }
        }
    }

    /// The time of the world ( `std::time` as the core takes it ): [`SystemTime`] is read off the clock the program puts in
    /// ( [`set_clock`](super::set_clock) ) - nanoseconds of Unix time on a board that knows the date, of its own start on one that
    /// does not.
    pub mod time {
        pub use core::time::Duration;

        /// A moment: the time from 1970-01-01 UTC, before it too.
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub struct SystemTime {
            secs: i64,
            /// 0 ..= 999 999 999.
            nanos: u32,
        }

        pub const UNIX_EPOCH: SystemTime = SystemTime { secs: 0, nanos: 0 };

        /// The moment is before the one it was measured from: by [`duration`](Self::duration).
        #[derive(Clone, Debug)]
        pub struct SystemTimeError(Duration);

        impl SystemTimeError {
            pub fn duration(&self) -> Duration {
                self.0
            }
        }

        impl core::fmt::Display for SystemTimeError {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("second time provided was later than self")
            }
        }

        impl core::error::Error for SystemTimeError {}

        const NANOS: i64 = 1_000_000_000;

        impl SystemTime {
            pub const UNIX_EPOCH: SystemTime = UNIX_EPOCH;

            /// The clock of [`set_clock`](super::super::set_clock) now.
            pub fn now() -> SystemTime {
                let n = super::super::now_nanos();
                SystemTime { secs: n.div_euclid(NANOS), nanos: n.rem_euclid(NANOS) as u32 }
            }

            /// The later moment less the sooner, the nanoseconds borrowing a second: no 128 bits, no division.
            pub fn duration_since(&self, earlier: SystemTime) -> Result<Duration, SystemTimeError> {
                let (later, sooner) = if earlier <= *self { (*self, earlier) } else { (earlier, *self) };
                let secs = later.secs.wrapping_sub(sooner.secs) as u64; // the later is not sooner: it fits
                let d = if sooner.nanos <= later.nanos {
                    Duration::new(secs, later.nanos - sooner.nanos)
                } else {
                    Duration::new(secs - 1, later.nanos + NANOS as u32 - sooner.nanos)
                };
                if earlier <= *self { Ok(d) } else { Err(SystemTimeError(d)) }
            }

            pub fn elapsed(&self) -> Result<Duration, SystemTimeError> {
                SystemTime::now().duration_since(*self)
            }

            pub fn checked_add(&self, d: Duration) -> Option<SystemTime> {
                let mut secs = self.secs.checked_add(i64::try_from(d.as_secs()).ok()?)?;
                let mut nanos = self.nanos + d.subsec_nanos();
                if NANOS as u32 <= nanos {
                    nanos -= NANOS as u32;
                    secs = secs.checked_add(1)?;
                }
                Some(SystemTime { secs, nanos })
            }

            pub fn checked_sub(&self, d: Duration) -> Option<SystemTime> {
                let mut secs = self.secs.checked_sub(i64::try_from(d.as_secs()).ok()?)?;
                let nanos = if d.subsec_nanos() <= self.nanos {
                    self.nanos - d.subsec_nanos()
                } else {
                    secs = secs.checked_sub(1)?;
                    self.nanos + NANOS as u32 - d.subsec_nanos()
                };
                Some(SystemTime { secs, nanos })
            }
        }

        impl core::ops::Add<Duration> for SystemTime {
            type Output = SystemTime;
            fn add(self, d: Duration) -> SystemTime {
                self.checked_add(d).expect("overflow when adding duration to instant")
            }
        }

        impl core::ops::Sub<Duration> for SystemTime {
            type Output = SystemTime;
            fn sub(self, d: Duration) -> SystemTime {
                self.checked_sub(d).expect("overflow when subtracting duration from instant")
            }
        }

        impl core::ops::AddAssign<Duration> for SystemTime {
            fn add_assign(&mut self, d: Duration) {
                *self = *self + d;
            }
        }

        impl core::ops::SubAssign<Duration> for SystemTime {
            fn sub_assign(&mut self, d: Duration) {
                *self = *self - d;
            }
        }
    }

    /// No threads where there is no OS: a wait spins.
    pub mod thread {
        pub fn yield_now() {
            core::hint::spin_loop();
        }
        pub fn sleep(_: core::time::Duration) {
            core::hint::spin_loop();
        }
    }

    /// No stack is read where there is no OS.
    pub mod backtrace {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum BacktraceStatus {
            Unsupported,
            Disabled,
            Captured,
        }

        pub struct Backtrace;

        impl Backtrace {
            pub fn capture() -> Backtrace {
                Backtrace
            }

            pub fn status(&self) -> BacktraceStatus {
                BacktraceStatus::Unsupported
            }
        }

        impl core::fmt::Display for Backtrace {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("unsupported backtrace")
            }
        }
    }
}
