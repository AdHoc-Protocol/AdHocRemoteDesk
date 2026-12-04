// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Incremental decoding from varint-encoded UTF-16 units into UTF-8.
//!
//! Length-prefixed strings begin with a code-unit count; chain text streams omit that prefix. ASCII
//! runs are copied directly, and character batches use the fast paths in
//! [`crate::lib::adhoc::ascii`]. State retains incomplete units and surrogate pairs between input
//! windows.

use super::*;
use alloc::{string::String, vec::Vec};

/// How many strings given up by collections a receiver keeps.
const SPARES_MAX: usize = 256;
/// The longest memory of such a string kept.
const SPARE_BYTES_MAX: usize = 256;

impl RxState {
    /// The received string, taken (`get_string`).
    #[inline]
    pub fn get_string(&mut self) -> Option<String> {
        self.str.take()
    }

    /// The received string into the field `dst`: the string it held gives its memory to the next
    /// one received (a field received again and again allocates nothing once the sizes settle).
    #[inline]
    pub fn get_string_into(&mut self, dst: &mut Option<String>) {
        if let Some(old) = core::mem::replace(dst, self.str.take()) {
            if self.spare.capacity() < old.capacity() {
                self.spare = old.into_bytes();
            }
        }
    }

    /// The received string into the storage of a field that is not null (a pack's own `_new()`, an
    /// item of a collection): as [`get_string_into`](Self::get_string_into), the string it held gives
    /// its memory to the next one received.
    #[inline]
    pub fn get_string_to(&mut self, dst: &mut String) {
        if let Some(s) = self.str.take() {
            let old = core::mem::replace(dst, s);
            if self.spare.capacity() < old.capacity() {
                self.spare = old.into_bytes();
            }
        }
    }

    /// A string a collection gave up when received again: its memory for the strings to come in this pack - what it does
    /// not take goes when it ends ( [`drop_spares`](Self::drop_spares) ). No more than [`SPARES_MAX`] are kept, none
    /// above [`SPARE_BYTES_MAX`]: the rest are dropped.
    #[inline]
    pub fn give_string(&mut self, s: String) {
        if self.spares.len() < SPARES_MAX && s.capacity() <= SPARE_BYTES_MAX {
            self.spares.push(s.into_bytes());
        }
    }

    /// Memory for the next string: the one a field gave up or the last a collection gave up, emptied.
    #[inline]
    pub(super) fn spare_bytes(&mut self) -> Vec<u8> {
        let mut v = core::mem::take(&mut self.spare);
        if v.capacity() == 0 {
            v = self.spares.pop().unwrap_or_default();
        }
        v.clear();
        v
    }
}

impl<'a> Rx<'a> {
    /// A string - its length, then its UTF-16 units, each a varint - into the receiver
    /// (`try_get_string`).
    pub fn try_get_string(&mut self, max_chars: u32, get_string_case: u32) -> bool {
        // The common case first: the length in one byte, every character ASCII and in the window -
        // one write of the state, the string; the counters below are for a string cut by the
        // window, every path that reads them sets them first.
        let p = self.byte_;
        if p < self.byte_max {
            // the length a varint of one byte, or of two ( up to 16383 characters )
            let b0 = self.buffer[p] as usize;
            let (len, h) = if b0 < 0x80 {
                (b0, 1)
            } else if p + 1 < self.byte_max && self.buffer[p + 1] < 0x80 {
                (b0 & 0x7F | (self.buffer[p + 1] as usize) << 7, 2)
            } else {
                (usize::MAX, 0)
            };
            if len as u64 <= max_chars as u64 && p + h + len <= self.byte_max {
                let src = &self.buffer[p + h..p + h + len];
                if len <= 32 {
                    // a short string: checked for ASCII by word loads, then copied into its memory by
                    // the same words - no call of memcpy, no scan of bytes; one that is not ASCII goes
                    // below and takes no memory here
                    if crate::lib::adhoc::ascii::is_short(src) {
                        let mut v = self.st.spare_bytes();
                        v.reserve(len);
                        // SAFETY: `v` has room for `len` bytes and is not the window; they are ASCII
                        unsafe {
                            crate::lib::adhoc::ascii::copy_short(src, v.as_mut_ptr());
                            v.set_len(len);
                        }
                        self.st.str = Some(unsafe { String::from_utf8_unchecked(v) });
                        self.byte_ = p + h + len;
                        return true;
                    }
                } else if crate::lib::adhoc::ascii::prefix(src) == len {
                    let mut v = self.st.spare_bytes();
                    v.extend_from_slice(src);
                    // SAFETY: every byte is ASCII
                    self.st.str = Some(unsafe { String::from_utf8_unchecked(v) });
                    self.byte_ = p + h + len;
                    return true;
                }
            }
        }
        self.get_string_rest(max_chars, get_string_case)
    }

    /// The rest of [`try_get_string`](Self::try_get_string): a length of more bytes, a string the window cuts or not all ASCII.
    /// Where there is no OS a call of its own, the last of `try_get_string`: the frame of the common case is not under the parse
    /// of the characters - the deepest stack of a receive is the less by it.
    #[cfg_attr(target_os = "none", inline(never))]
    #[cfg_attr(not(target_os = "none"), inline(always))]
    fn get_string_rest(&mut self, max_chars: u32, get_string_case: u32) -> bool {
        self.st.u4 = max_chars;
        self.st.u8_ = u64::MAX; // the length is not received yet
        self.st.u8 = 0;
        self.st.bytes_left = 0;
        if self.varint() {
            if !self.string_length() {
                return false;
            }
            if self.getting_string() {
                return true;
            }
        }
        self.slot().state = get_string_case;
        self.st.mode = mode::STR;
        self.st.resume_str = Self::resume_string;
        false
    }

    /// A string the window cut goes on here, in the next window: the slot `resume_str` of the state ( `Rx::resume`,
    /// `mode::STR` ). 1 - the string is whole, 0 - the window ended, -1 - the error of the state is set.
    fn resume_string(rx: &mut Rx<'_>) -> i8 {
        if rx.st.u8_ == u64::MAX {
            // the length is still unfinished
            if !rx.varint() {
                return 0;
            }
            if !rx.string_length() {
                return -1; // the error is set
            }
        }
        if rx.getting_string() {
            1
        } else {
            0
        }
    }

    /// The length of the string is received: checked against the limit, the counters of its characters set. `false` - above the
    /// limit, the error of the receive is set in place.
    pub(super) fn string_length(&mut self) -> bool {
        if (self.st.u4 as u64) < self.st.u8 {
            self.st.error = Some(RxError::Overflow {
                got: self.st.u8,
                max: self.st.u4 as u64,
            });
            return false;
        }
        self.st.u8_ = self.st.u8; // the length
        self.st.u4 = 0; // characters received
        self.st.u8 = 0; // a character cut by a window
        self.st.bytes_left = 0;
        self.st.wide = false;
        self.st.bys.clear();
        self.st.hi = 0;
        true
    }

    /// Goes on with the characters of the string: taken for ASCII until a byte above 0x7F.
    pub(super) fn getting_string(&mut self) -> bool {
        let len = self.st.u8_ as usize;
        if !self.st.wide {
            let from = self.st.u4 as usize;
            let n = self.remaining().min(len - from);
            let src = &self.buffer[self.byte_..self.byte_ + n];
            let ascii = crate::lib::adhoc::ascii::prefix(src);
            match if ascii == n { None } else { Some(ascii) } {
                None => {
                    if n == len {
                        // the whole string in this window
                        let mut v = self.st.spare_bytes();
                        v.extend_from_slice(src);
                        // SAFETY: every byte is ASCII
                        self.st.str = Some(unsafe { String::from_utf8_unchecked(v) });
                        self.byte_ += n;
                        self.st.u4 = len as u32;
                        return true;
                    }
                    if from == 0 {
                        self.st.bys.reserve(len); // one allocation for a string cut by windows
                    }
                    self.st.bys.extend_from_slice(src);
                    self.byte_ += n;
                    self.st.u4 = (from + n) as u32;
                    if from + n < len {
                        return false;
                    }
                    let spare = self.st.spare_bytes();
                    let bys = core::mem::replace(&mut self.st.bys, spare);
                    // SAFETY: every byte is ASCII
                    self.st.str = Some(unsafe { String::from_utf8_unchecked(bys) });
                    return true;
                }
                Some(at) => {
                    // the ASCII before `at` is UTF-8 already: the rest is decoded straight into
                    // UTF-8 too
                    let st = &mut *self.st;
                    // a byte a character at least - the string is no shorter; the kernels reserve
                    // the rest a window at a time, by the bytes in it: the string handed over does
                    // not hold three times its length, a length declared and not sent does not take
                    // memory
                    st.bys.reserve(len - from);
                    st.bys.extend_from_slice(&src[..at]);
                    self.byte_ += at;
                    st.u4 = (from + at) as u32;
                    st.wide = true;
                }
            }
        }
        self.getting_chars(len)
    }

    /// The characters of the string, each a varint, until `target` of them (`getting_chars`).
    /// Decodes straight into UTF-8: runs of ASCII are copied whole, every other unit is a varint of
    /// 2-3 bytes; a surrogate pair is one character, an unpaired surrogate is U+FFFD (as
    /// `String::from_utf16_lossy` makes it). Where there is no OS a call of its own, the last of
    /// [`getting_string`](Self::getting_string): its frame is not under this loop.
    #[cfg_attr(target_os = "none", inline(never))]
    pub(super) fn getting_chars(&mut self, target: usize) -> bool {
        let st = &mut *self.st;
        let mut pos = self.byte_;
        let limit = self.byte_max;
        let mut count = st.u4 as usize;
        let mut val = st.u8;
        let mut shift = st.bytes_left;
        while count < target && pos < limit {
            if shift == 0 && st.hi == 0 {
                let run = crate::lib::adhoc::ascii::prefix(&self.buffer[pos..limit.min(pos + (target - count))]);
                if 0 < run {
                    st.bys.extend_from_slice(&self.buffer[pos..pos + run]);
                    pos += run;
                    count += run;
                    continue;
                }
                // a run of units below 0x800, ASCII among them: 8 bytes a step, each the same
                // length in varints and in UTF-8
                let (n, units) = crate::lib::adhoc::ascii::varints_to_short(&self.buffer[pos..limit], target - count, &mut st.bys);
                if 0 < n {
                    pos += n;
                    count += units;
                    continue;
                }
                // a run of units U+0800..=U+FFFF: two or three bytes each in varints, three in
                // UTF-8
                let (n, units) = crate::lib::adhoc::ascii::varints_to_three(&self.buffer[pos..limit], target - count, &mut st.bys);
                if 0 < n {
                    pos += n;
                    count += units;
                    continue;
                }
                // the rest of every width in one loop: surrogate pairs, short runs and the changes
                // of width of mixed text - not a unit at a time
                let (n, units) = crate::lib::adhoc::ascii::varints_to_utf8(&self.buffer[pos..limit], target - count, &mut st.bys);
                if 0 < n {
                    pos += n;
                    count += units;
                    continue;
                }
            }
            let b = self.buffer[pos];
            pos += 1;
            if 0x80 <= b {
                if shift < crate::lib::adhoc::varint_text::UNIT_SHIFT_MAX {
                    val |= ((b & 0x7F) as u64) << shift;
                    shift += 7;
                } else {
                    // past three bytes: the byte that ends the unit makes U+FFFD
                    shift = crate::lib::adhoc::varint_text::UNIT_BROKEN;
                }
                continue;
            }
            let unit = crate::lib::adhoc::varint_text::end_unit(val as u32, b, shift);
            count += 1;
            val = 0;
            shift = 0;
            crate::lib::adhoc::ascii::push_unit(&mut st.bys, &mut st.hi, unit);
        }
        self.byte_ = pos;
        st.u4 = count as u32;
        if count < target {
            st.u8 = val;
            st.bytes_left = shift;
            return false;
        }
        crate::lib::adhoc::ascii::end_units(&mut st.bys, &mut st.hi);
        let spare = st.spare_bytes();
        let bys = core::mem::replace(&mut st.bys, spare);
        // SAFETY: only whole characters were written
        st.str = Some(unsafe { String::from_utf8_unchecked(bys) });
        true
    }
}
