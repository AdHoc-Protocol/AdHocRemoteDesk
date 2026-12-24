// Copyright 2025 Chikirev Sirguy, Unirail Group
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Compact collections, queues, and reusable storage for protocol state.
//!
//! | Types | Storage and use |
//! |-------|-----------------|
//! | [`PrimitiveMap`], [`PrimitiveSet`] | Split key/value hash tables for cheap `Copy` keys |
//! | [`Map`], [`NullableSet`] | Cached hashes and borrowed-key lookups |
//! | [`ByteMap`], [`ByteSet`] | One-byte key domain with bitset presence |
//! | [`TwoBytesMap`], [`TwoBytesSet`] | Hash tables that switch to direct indexing when dense |
//! | [`BitList`], [`BitsList`] | Packed bits and fixed-width integers |
//! | [`NullablePrimitiveList`], [`NullableObjectList`] | Sparse or flat optional values |
//! | [`RingBuffer`] | Bounded queue with sequence-numbered slots |
//! | [`Pool`] | Thread-local magazines backed by a shared depot |
//!
//! Nullable collection variants reserve separate storage for the `None` key. Hash collections
//! accept a `BuildHasher` and default to `rustc_hash::FxBuildHasher`; key equality uses `Eq`.
//! [`ByteKey`] and [`TwoBytesKey`] define the key conversions for bounded key domains. Shared and
//! mutable access follow Rust borrowing rules. [`Token`] provides resumable slot access with
//! explicit invalidation rules.

mod lohi;

pub mod keys;
pub mod map;
pub mod pool;
pub mod ring_buffer;
pub mod token;

pub use keys::{ByteKey, TwoBytesKey};
pub use map::Map;
pub use pool::Pool;
pub use ring_buffer::RingBuffer;
pub use token::{Token, NULL_TOKEN};

/// The hash of one entry of an unordered collection, alone: the collection sums them, so the order
/// does not count.
#[inline]
pub(crate) fn entry_hash<T: core::hash::Hash + ?Sized>(entry: &T) -> u64 {
    use core::hash::Hasher;
    let mut h = rustc_hash::FxHasher::default();
    entry.hash(&mut h);
    entry_mix(h.finish())
}

/// Mixes the hash of one entry of an unordered collection before the collection adds it to the
/// others. FxHasher is a multiply: its hashes add up as the values do, so a plain sum of them
/// lets `{1, 4}` meet `{2, 3}` and a map meet the one with two values swapped. Mixed, every
/// entry adds an unrelated number. The finalizer of MurmurHash3 ( `fmix64` ).
#[inline(always)]
pub fn entry_mix(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^ (h >> 33)
}
