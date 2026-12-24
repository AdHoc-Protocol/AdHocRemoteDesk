//! The slots of the levels of a pack: values of one array, a level - its index. A nested pack goes to the next slot, back - to the
//! previous one: no slot names another. The array is lent by the owner of the state ( a `Receiver` / `Transmitter`: the slots the
//! generated host names, as many as its packs nest ) or is the state's own ( a state with no owner, the levels past the lent ones ).
//! A host none of whose packs has a collection field takes the core of a slot ( [`SlotCore`] ): the rest of the slot is never
//! touched then. The levels the slots may take are named by the host too ( the `M` of [`Whole`] / [`Cores`] ): deeper - the error
//! "too deep". A host whose slots are all its packs take ( `N == M` ) has no code of growth.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::mem::size_of;

/// The levels of packs a receive or a send takes when the description names no limit ( `[MaxDepth]` of a recursive pack ).
pub const DEPTH_MAX: usize = 64;

/// The core of a slot: all a level of packs with no collection field takes. The head of `RxSlot` and `TxSlot` ( `repr(C)` ): the
/// header of a pack ( `index0`, `index_max0` ) is in it.
#[derive(Debug, Default, Clone, Copy)]
#[repr(C)]
pub struct SlotCore {
    pub state: u32,
    pub fields_nulls: i32,
    pub index0: i32,
    pub index_max0: i32,
}

/// The slots an owner lends to its state ( [`Lend`] ): the first one, the bytes of a slot ( a slot or its core ), the slots there, the
/// levels they may grow to and the growth ( none when they may not ).
pub struct Lent<F: Default> {
    pub(crate) first: *mut u8,
    pub(crate) size: usize,
    pub(crate) n: usize,
    pub(crate) max: usize,
    pub(crate) grow: Option<fn(&mut Levels<F>, usize, usize)>,
}

/// The slots an owner lends to its state; `F` - the whole slot ( `RxSlot` / `TxSlot` ), `Slot` - the slot of the array: `F` or
/// [`SlotCore`].
///
/// # Safety
/// The slots are there, of the bytes said, aligned as the slot: a reference to the slot of a level may span the bytes of a
/// whole slot ( `RxSlot`, `TxSlot` ) from any of them.
pub unsafe trait Lend<F: Default> {
    type Slot: Default;
    fn lend(&mut self) -> Lent<F>;
}

/// The slots of the levels of a state; `F` - the whole slot ( `RxSlot` / `TxSlot` ), its head - [`SlotCore`].
pub struct Levels<F: Default> {
    /// The slot of the level the code is at.
    pub(crate) slot: *mut SlotCore,
    /// The slot of level 0.
    slots: *mut SlotCore,
    /// The bytes of a slot: `size_of::<F>()` or `size_of::<SlotCore>()`.
    size: usize,
    /// The slots there.
    n: usize,
    /// The slots are the owner's: `lend` moves them with the owner.
    lent: bool,
    /// The owner's slots, as it lent them last: a new pack goes back to them ( `start` ).
    owner: *mut SlotCore,
    owner_n: usize,
    /// The levels the slots may grow to; deeper - "too deep".
    pub(crate) max: usize,
    /// The growth, of the slot of the owner ( `grow_as` ); none - the slots may not grow.
    grow: Option<fn(&mut Levels<F>, usize, usize)>,
    /// The state's own slots ( a boxed slice ), their number and their drop; null - none.
    own: *mut u8,
    own_n: usize,
    free: Option<unsafe fn(*mut u8, usize)>,
    _f: core::marker::PhantomData<F>,
}

// SAFETY: the slots are the state's own or of its owner, that goes with it
unsafe impl<F: Default + Send> Send for Levels<F> {}

impl<F: Default> Levels<F> {
    /// `own` - a whole slot of the state's own ( a state with no owner ); else none until the owner lends its slots.
    pub(crate) fn new(own: bool) -> Self {
        let mut l = Self {
            slot: core::ptr::null_mut(),
            slots: core::ptr::null_mut(),
            size: size_of::<F>(),
            n: 0,
            lent: !own,
            owner: core::ptr::null_mut(),
            owner_n: 0,
            max: 0,
            grow: None,
            own: core::ptr::null_mut(),
            own_n: 0,
            free: None,
            _f: core::marker::PhantomData,
        };
        if own {
            l.max = DEPTH_MAX;
            l.grow = Some(Self::grow_as::<F>);
            l.own_as::<F>(1, 0);
        }
        l
    }

    /// The slot of level `i` ( no read: a pointer only ).
    #[inline(always)]
    pub(crate) fn at(&self, i: usize) -> *mut SlotCore {
        self.slots.cast::<u8>().wrapping_add(i * self.size).cast()
    }

    /// The slots there.
    #[inline(always)]
    pub(crate) fn len(&self) -> usize {
        self.n
    }

    /// The slot of level `i` as a whole slot: of a host with collection fields.
    #[inline(always)]
    pub(crate) fn is_whole(&self) -> bool {
        self.size == size_of::<F>()
    }

    /// The code goes to `level`.
    #[inline(always)]
    pub(crate) fn set(&mut self, level: usize) {
        self.slot = self.at(level);
    }

    /// A level down, into a nested pack: the next slot.
    #[inline(always)]
    pub(crate) fn next(&mut self) {
        self.slot = self.slot.cast::<u8>().wrapping_add(self.size).cast();
    }

    /// A level up, back from a nested pack: the previous slot.
    #[inline(always)]
    pub(crate) fn previous(&mut self) {
        self.slot = self.slot.cast::<u8>().wrapping_sub(self.size).cast();
    }

    /// A slot for level `l`, the code at `level`: past the slots there - the state's own ones, up to `max` levels. false - deeper.
    #[inline(always)]
    pub(crate) fn ensure(&mut self, l: usize, level: usize) -> bool {
        l < self.n || self.deeper(l, level)
    }

    #[cold]
    #[inline(never)]
    fn deeper(&mut self, l: usize, level: usize) -> bool {
        match self.grow {
            Some(grow) if l < self.max => {
                grow(self, l, level);
                true
            }
            _ => false,
        }
    }

    /// The growth of slots of `S`: named by the owner only when its slots may grow.
    pub(crate) fn grow_as<S: Default>(&mut self, l: usize, level: usize) {
        let n = (l + 1).max(self.n * 2).min(self.max);
        self.own_as::<S>(n, level);
    }

    /// The slots become the state's own, `n` of `S`: the ones there go first ( the owner's are taken, a default left there ).
    fn own_as<S: Default>(&mut self, n: usize, level: usize) {
        let mut w: Vec<S> = Vec::with_capacity(n);
        for i in 0..self.n {
            // SAFETY: slot i of the state, of the bytes of S
            w.push(core::mem::take(unsafe { &mut *self.slots.cast::<S>().add(i) }));
        }
        w.resize_with(n, S::default);
        let p = Box::into_raw(w.into_boxed_slice()).cast::<S>();
        self.drop_own();
        self.own = p.cast();
        self.own_n = n;
        self.free = Some(Self::free_as::<S>);
        self.slots = p.cast();
        self.n = n;
        self.lent = false;
        self.slot = self.at(level);
    }

    /// # Safety
    /// `p` - `n` slots of `S` of `own_as`.
    unsafe fn free_as<S>(p: *mut u8, n: usize) {
        // SAFETY: the boxed slice of own_as
        drop(unsafe { Box::from_raw(core::ptr::slice_from_raw_parts_mut(p.cast::<S>(), n)) });
    }

    fn drop_own(&mut self) {
        if let Some(free) = self.free.take() {
            // SAFETY: the slots of own_as
            unsafe { free(self.own, self.own_n) };
            self.own = core::ptr::null_mut();
        }
    }

    /// The owner's slots where it is now ( it moves with them ): each call of the owner into the state begins with it.
    #[inline(always)]
    pub(crate) fn lend(&mut self, lent: Lent<F>, level: usize) {
        self.owner = lent.first.cast();
        self.owner_n = lent.n;
        self.max = lent.max;
        self.grow = lent.grow;
        if self.lent {
            self.slots = self.owner;
            self.size = lent.size;
            self.n = lent.n;
            self.slot = self.at(level);
        }
    }

    /// A new pack: its first slot. A state that took its own slots past the owner's goes back to them.
    #[inline(always)]
    pub(crate) fn start(&mut self) {
        if !self.lent && !self.owner.is_null() {
            self.back();
        }
        self.slot = self.slots;
    }

    #[cold]
    #[inline(never)]
    fn back(&mut self) {
        self.drop_own();
        self.slots = self.owner;
        self.n = self.owner_n;
        self.lent = true;
    }

    /// The state leaves its owner ( a parked pack ): the owner's slots, of `S`, become its own.
    pub(crate) fn own<S: Default>(&mut self, level: usize) {
        if self.lent && !self.slots.is_null() {
            self.own_as::<S>(self.n, level);
        }
        self.owner = core::ptr::null_mut();
        self.owner_n = 0;
        self.slot = self.at(level);
    }

    /// Each slot as new.
    pub(crate) fn reset(&mut self) {
        for i in 0..self.n {
            if self.is_whole() {
                // SAFETY: slot i, a whole one
                unsafe { *self.at(i).cast::<F>() = F::default() };
            } else {
                // SAFETY: slot i
                unsafe { *self.at(i) = SlotCore::default() };
            }
        }
    }

    /// The state of the slot of level `i`.
    #[inline(always)]
    pub(crate) fn state(&self, i: usize) -> u32 {
        // SAFETY: i < len
        unsafe { (*self.at(i)).state }
    }
}

impl<F: Default> Drop for Levels<F> {
    fn drop(&mut self) {
        self.drop_own();
    }
}

/// `N` whole slots ( a host with collection fields ), that may grow to `M` levels.
#[repr(C)]
pub struct Whole<S, const N: usize, const M: usize>(pub [S; N]);

impl<S: Default, const N: usize, const M: usize> Default for Whole<S, N, M> {
    fn default() -> Self {
        Self(core::array::from_fn(|_| S::default()))
    }
}

// SAFETY: N slots of S, aligned as S
unsafe impl<S: Default, const N: usize, const M: usize> Lend<S> for Whole<S, N, M> {
    type Slot = S;
    #[inline(always)]
    fn lend(&mut self) -> Lent<S> {
        Lent { first: self.0.as_mut_ptr().cast(), size: size_of::<S>(), n: N, max: if N < M { M } else { N }, grow: if N < M { Some(Levels::<S>::grow_as::<S>) } else { None } }
    }
}

/// `N` cores of slots, and past them the bytes up to a whole slot `TAIL` ( `size_of` of it less the core ): a reference to a
/// whole slot from the last core stays in this. They may grow to `M` levels.
#[repr(C, align(8))]
pub struct Cores<const N: usize, const TAIL: usize, const M: usize> {
    cores: [SlotCore; N],
    tail: [u8; TAIL],
}

impl<const N: usize, const TAIL: usize, const M: usize> Default for Cores<N, TAIL, M> {
    fn default() -> Self {
        Self { cores: [SlotCore::default(); N], tail: [0; TAIL] }
    }
}

// SAFETY: N cores, aligned as a whole slot ( 8 ), and its bytes past the last one
unsafe impl<F: Default, const N: usize, const TAIL: usize, const M: usize> Lend<F> for Cores<N, TAIL, M> {
    type Slot = SlotCore;
    #[inline(always)]
    fn lend(&mut self) -> Lent<F> {
        Lent { first: self.cores.as_mut_ptr().cast(), size: size_of::<SlotCore>(), n: N, max: if N < M { M } else { N }, grow: if N < M { Some(Levels::<F>::grow_as::<SlotCore>) } else { None } }
    }
}
