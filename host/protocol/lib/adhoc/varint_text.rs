// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Varint encoding of UTF-16 code units.
//!
//! Each `u16` uses one to three bytes with seven payload bits per byte and a continuation bit on
//! every byte except the last. ASCII units use one byte. The codec accepts `&[u16]` and appends
//! decoded units to `Vec<u16>`, preserving unpaired surrogates that cannot be stored directly in a
//! Rust `String`.

use alloc::vec::Vec;

/// Suggested decoder batch size. The codec appends directly to the destination and does not
/// allocate a separate scratch buffer.
pub const VARINT_SCRATCH: usize = 256;

/// ASCII fast-path backoff interval reserved for callers. The codecs in this module do not consult
/// this constant.
pub const VARINT_BACKOFF: i32 = 24;

/// The exact number of bytes needed to varint-encode `src`: one byte per code unit, plus a
/// continuation byte for each `>= 0x80`, plus one more for each `>= 0x4000`.
pub fn varint_bytes(src: &[u16]) -> usize {
    // no branch: the compiler counts a vector of units at a time
    src.len() + src.iter().map(|&ch| (0x80 <= ch) as usize + (0x4000 <= ch) as usize).sum::<usize>()
}

/// The number of characters encoded by the `src` bytes: a character ends on the one byte per
/// sequence whose high bit is CLEAR.
pub fn varint_chars(src: &[u8]) -> usize {
    src.iter().map(|&b| (b < 0x80) as usize).sum() // no branch: a vector of bytes at a time
}

/// Encodes `src` into `dst`, stopping at the first character that does not fit whole.
///
/// Returns a 64-bit word: the high 32 bits hold the index in `src` of the next unprocessed code
/// unit (`src.len()` when all fit), the low 32 bits the number of bytes written to `dst`.
pub fn varint_encode(src: &[u16], dst: &mut [u8]) -> u64 {
    let (mut src_from, mut dst_from) = (0usize, 0usize);
    while src_from < src.len() {
        // eight ASCII units at a time: one byte each, narrowed in one pass
        while src_from + 8 <= src.len() && dst_from + 8 <= dst.len() {
            let chunk: &[u16; 8] = src[src_from..src_from + 8].try_into().unwrap();
            if chunk.iter().fold(0u16, |a, &c| a | c) & 0xFF80 != 0 {
                break;
            }
            let out: &mut [u8; 8] = (&mut dst[dst_from..dst_from + 8]).try_into().unwrap();
            for k in 0..8 {
                out[k] = chunk[k] as u8;
            }
            src_from += 8;
            dst_from += 8;
        }
        if src_from == src.len() {
            break;
        }
        let ch = src[src_from] as usize;
        if ch < 0x80 {
            if dst_from == dst.len() {
                break;
            }
            dst[dst_from] = ch as u8;
            dst_from += 1;
        } else if ch < 0x4000 {
            if dst.len() - dst_from < 2 {
                break;
            }
            dst[dst_from] = (0x80 | ch) as u8;
            dst[dst_from + 1] = (ch >> 7) as u8;
            dst_from += 2;
        } else {
            if dst.len() - dst_from < 3 {
                break;
            }
            dst[dst_from] = (0x80 | ch) as u8;
            dst[dst_from + 1] = (0x80 | (ch >> 7)) as u8;
            dst[dst_from + 2] = (ch >> 14) as u8;
            dst_from += 3;
        }
        src_from += 1;
    }
    ((src_from as u64) << 32) | dst_from as u64
}

/// The shift a unit gets to: three bytes at most, the last of them with 2 bits.
pub(crate) const UNIT_SHIFT_MAX: i32 = 14;

/// The shift of a unit that went past three bytes: its bits are dropped, the byte that ends it
/// makes U+FFFD.
pub(crate) const UNIT_BROKEN: i32 = 21;

/// A unit of more than three bytes, or above U+FFFF: told to the handler of the errors of the
/// receive, mended as U+FFFD - the stream goes on, the count of the characters (the bytes that end
/// one) as it was.
#[cold]
#[inline(never)]
pub(crate) fn broken_unit() -> u16 {
    crate::lib::adhoc::connection::receiver::on_error::rx(
        crate::lib::adhoc::connection::receiver::on_error::RxOnError::BytesDistortion,
        &"a UTF-16 unit of more than three varint bytes, or above U+FFFF: mended with U+FFFD",
    );
    0xFFFD
}

/// The unit a varint ends with the byte `b` (below 0x80) at `shift`, `acc` the bits before it.
#[inline(always)]
pub(crate) fn end_unit(acc: u32, b: u8, shift: i32) -> u16 {
    if shift < UNIT_SHIFT_MAX || (shift == UNIT_SHIFT_MAX && b <= 3) {
        (acc | (b as u32) << shift) as u16
    } else {
        broken_unit()
    }
}

/// Decodes varint-encoded bytes, appending to `dst` .
///
/// `ret` carries resume state across calls: the low 16 bits are the partial character, the next 8
/// bits the payload bits already accumulated for it. The return value is the state to pass as `ret`
/// to the next call; `0` means a character boundary. A unit of more than three bytes, or above
/// U+FFFF, is U+FFFD ([`broken_unit`]).
pub fn varint_decode(src: &[u8], ret: i32, dst: &mut Vec<u16>) -> i32 {
    let mut ch = ret & 0xFFFF;
    let mut s = (ret >> 16) & 0xFF;
    if src.is_empty() {
        return ret;
    }
    let mut i = 0;
    while i < src.len() {
        if s == 0 {
            // on a character boundary: a run of ASCII bytes is a run of characters, widened in one
            // pass
            let n = crate::lib::adhoc::ascii::prefix(&src[i..]);
            if 0 < n {
                dst.extend(src[i..i + n].iter().map(|&b| b as u16));
                i += n;
                continue;
            }
        }
        let b = src[i] as i32;
        i += 1;
        if b < 0x80 {
            dst.push(end_unit(ch as u32, b as u8, s));
            s = 0;
            ch = 0;
        } else if s < UNIT_SHIFT_MAX {
            ch |= (b & 0x7F) << s;
            s += 7;
        } else {
            // a fourth byte: past what 16 bits take - no shift past 14, the state keeps its fields
            ch = 0;
            s = UNIT_BROKEN;
        }
    }
    (s << 16) | ch
}

// Tests
