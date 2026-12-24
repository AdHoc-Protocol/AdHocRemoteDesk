// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Protocol utility types: the cell of what only the thread of a connection touches, a large array of constant length in the
//! heap; in files of their own, laid only with what names them - the nullable bool, Base64 decoding and byte search.

// OwnCell

use alloc::{boxed::Box, vec::Vec};

/// What only the thread that runs a connection touches ( its loop - [`crate::lib::adhoc::connection::external::External::on_its_thread`] ):
/// an actor of the connection, the position of its receiver - lent with no lock, one thing at a time runs there. A lend from
/// inside a lend of the same cell ( a handler that reaches its own actor again ) panics: the value is lent already.
pub struct OwnCell<T> {
    v: core::cell::UnsafeCell<T>,
    lent: core::cell::Cell<bool>,
}

// SAFETY: the value moves between threads only with the connection ( `T: Send` ); it is touched only on the thread that runs
// the connection, or where nothing else runs it ( `lend` )
unsafe impl<T: Send> Sync for OwnCell<T> {}

impl<T> OwnCell<T> {
    pub const fn new(v: T) -> Self {
        Self { v: core::cell::UnsafeCell::new(v), lent: core::cell::Cell::new(false) }
    }

    /// The value, the cell gone: nothing lends it any more.
    #[inline(always)]
    pub fn into_inner(self) -> T {
        self.v.into_inner()
    }

    /// The value is lent now: a lend runs further up the stack - asked on the thread that runs the connection.
    #[inline(always)]
    pub fn lent(&self) -> bool {
        self.lent.get()
    }

    /// The value, lent to `f`.
    ///
    /// # Safety
    ///
    /// On the thread that runs the connection, or where no thread runs it ( a parked session: its journal held, a session not
    /// seated yet ).
    #[inline(always)]
    pub unsafe fn lend<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        struct Back<'a>(&'a core::cell::Cell<bool>);
        impl Drop for Back<'_> {
            #[inline(always)]
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        assert!(!self.lent.replace(true), "the actor is lent already: reached again from inside its own handler");
        let _back = Back(&self.lent);
        f(&mut *self.v.get())
    }
}

impl<T: Default> Default for OwnCell<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

// NullableBool

// A large array of constant length in the heap

/// The items of `v` as an array of constant length in the heap: its bytes are never on the stack
/// (`Box::new([ … ])` builds the array there first). The generated code keeps an array of constant
/// length larger than 512 bytes this way.
#[inline]
pub fn boxed_array<T, const N: usize>(v: Vec<T>) -> Box<[T; N]> {
    match v.into_boxed_slice().try_into() {
        Ok(a) => a,
        Err(v) => panic!("an array of {N} items, not of {}", v.len()),
    }
}

/// An array of constant length in the heap, each item what `item` gives for its index.
#[inline]
pub fn boxed_array_with<T, const N: usize>(item: impl FnMut(usize) -> T) -> Box<[T; N]> {
    boxed_array((0..N).map(item).collect())
}

// Base64 decode

// Boyer-Moore string search
#[path = "boyer_moore.rs"]
pub mod boyer_moore;
