// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! CRC-32C ( Castagnoli ): the check of a framed pack and of the service packs of control.

/// Length of the CRC checksum in bytes on the wire (`CRC_LEN_BYTES`).
pub const CRC_LEN_BYTES: usize = 4;

/// CRC-32C tables for a processor without the instruction, built at compile time: `CRC32C_T[0]` is
/// the byte table, `CRC32C_T[k]` the CRC of a byte followed by `k` zero bytes - eight independent
/// lookups take eight bytes at once (slicing-by-8). Eight tables ( 8 KB ) where they stay in the data
/// cache: a 64-bit core. A 32-bit one keeps the first ( 1 KB ), a byte a step: on a microcontroller
/// the eight push the code out of a small flash cache ( ESP32-C3: 16 KB for code and data, the
/// framing of a pack took twice the cycles ) and take 7 KB more of its flash.
static CRC32C_T: [[u32; 256]; SLICES] = {
    let mut t = [[0u32; 256]; SLICES];
    let mut k = 0;
    while k < SLICES {
        t[k] = CRC32C_TABLES[k];
        k += 1;
    }
    t
};

#[cfg(target_pointer_width = "64")]
const SLICES: usize = 8;
#[cfg(not(target_pointer_width = "64"))]
const SLICES: usize = 1;

const CRC32C_TABLES: [[u32; 256]; 8] = {
    let mut t = [[0u32; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut b = 0;
        while b < 8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0x82F6_3B78 } else { c >> 1 };
            b += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut k = 1;
    while k < 8 {
        let mut i = 0;
        while i < 256 {
            let c = t[k - 1][i];
            t[k][i] = (c >> 8) ^ t[0][(c & 0xFF) as usize];
            i += 1;
        }
        k += 1;
    }
    t
};

/// The bytes of a block of each of the three runs of [`crc32c`].
const CRC_BLOCK: usize = 256;

/// Byte `k` of a crc32 state, value `v`, carried over [`CRC_BLOCK`] zero bytes:
/// `CRC32C_ZEROS[k][v]` - the state is linear in its bytes. Built at compile time, eight zero bytes
/// a step of the slicing tables.
static CRC32C_ZEROS: [[u32; 256]; 4] = {
    let t = &CRC32C_TABLES;
    let mut z = [[0u32; 256]; 4];
    let mut k = 0;
    while k < 4 {
        let mut v = 0;
        while v < 256 {
            let mut c = (v as u32) << (8 * k);
            let mut j = 0;
            while j < CRC_BLOCK {
                c = t[7][(c & 0xFF) as usize] ^ t[6][((c >> 8) & 0xFF) as usize] ^ t[5][((c >> 16) & 0xFF) as usize] ^ t[4][(c >> 24) as usize];
                j += 8;
            }
            z[k][v] = c;
            v += 1;
        }
        k += 1;
    }
    z
};

/// The crc32 state `c` carried over [`CRC_BLOCK`] zero bytes.
#[inline(always)]
fn crc32c_zeros(c: u32) -> u32 {
    let z = &CRC32C_ZEROS;
    z[0][(c & 0xFF) as usize] ^ z[1][((c >> 8) & 0xFF) as usize] ^ z[2][((c >> 16) & 0xFF) as usize] ^ z[3][(c >> 24) as usize]
}

/// The CRC-32C of `crc` followed by `data`: 0 to start, the result goes on with the next bytes. The
/// crc32 instruction where the processor has it: one waits for the one before it, so three runs go
/// side by side over neighbouring blocks of [`CRC_BLOCK`] bytes, the first one's CRC then carried
/// over the other two.
#[inline]
pub fn crc32c(crc: u32, data: &[u8]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        if crate::lib::adhoc::sys::is_x86_feature_detected!("sse4.2") {
            // SAFETY: the processor has SSE4.2
            return !unsafe { crc32c_sse42(!crc, data) };
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        if crate::lib::adhoc::sys::is_aarch64_feature_detected!("crc") {
            // SAFETY: the processor has the CRC instructions
            return !unsafe { crc32c_arm(!crc, data) };
        }
    }
    !crc32c_table(!crc, data)
}

/// The byte `i` of the byte table by its high byte: those are all different, so the high byte of the
/// register tells which entry the last step of the CRC used.
static CRC32C_BACK: [u8; 256] = {
    let mut b = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        b[(CRC32C_TABLES[0][i] >> 24) as usize] = i as u8;
        i += 1;
    }
    b
};

/// The value of the CRC-32C before the byte `b`, given the value after it: the step of the CRC taken
/// back. For the few bytes a frame holds behind its pack - the framing takes the CRC over a run
/// before the receiver has it, and takes back what the receiver did not consume.
#[inline]
pub fn crc_back(value: u32, b: u8) -> u32 {
    let s = !value;
    let i = CRC32C_BACK[(s >> 24) as usize];
    !((s ^ CRC32C_T[0][i as usize]) << 8 | (i ^ b) as u32)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn crc32c_sse42(crc: u32, data: &[u8]) -> u32 {
    use core::arch::x86_64::{_mm_crc32_u64, _mm_crc32_u8};
    let (p, n) = (data.as_ptr(), data.len());
    let word = |at: usize| (p.add(at) as *const u64).read_unaligned();
    let mut c = crc as u64;
    let mut i = 0;
    while i + 3 * CRC_BLOCK <= n {
        let (mut c1, mut c2) = (0u64, 0u64);
        let mut j = i;
        while j < i + CRC_BLOCK {
            c = _mm_crc32_u64(c, word(j));
            c1 = _mm_crc32_u64(c1, word(j + CRC_BLOCK));
            c2 = _mm_crc32_u64(c2, word(j + 2 * CRC_BLOCK));
            j += 8;
        }
        c = (crc32c_zeros(crc32c_zeros(c as u32) ^ c1 as u32) ^ c2 as u32) as u64;
        i += 3 * CRC_BLOCK;
    }
    while i + 8 <= n {
        c = _mm_crc32_u64(c, word(i));
        i += 8;
    }
    let mut crc = c as u32;
    while i < n {
        crc = _mm_crc32_u8(crc, *p.add(i));
        i += 1;
    }
    crc
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "crc")]
unsafe fn crc32c_arm(mut crc: u32, data: &[u8]) -> u32 {
    use core::arch::aarch64::{__crc32cb, __crc32cd};
    let (p, n) = (data.as_ptr(), data.len());
    let word = |at: usize| (p.add(at) as *const u64).read_unaligned();
    let mut i = 0;
    while i + 3 * CRC_BLOCK <= n {
        let (mut c1, mut c2) = (0u32, 0u32);
        let mut j = i;
        while j < i + CRC_BLOCK {
            crc = __crc32cd(crc, word(j));
            c1 = __crc32cd(c1, word(j + CRC_BLOCK));
            c2 = __crc32cd(c2, word(j + 2 * CRC_BLOCK));
            j += 8;
        }
        crc = crc32c_zeros(crc32c_zeros(crc) ^ c1) ^ c2;
        i += 3 * CRC_BLOCK;
    }
    while i + 8 <= n {
        crc = __crc32cd(crc, word(i));
        i += 8;
    }
    while i < n {
        crc = __crc32cb(crc, *p.add(i));
        i += 1;
    }
    crc
}

/// The CRC by the one table on a 32-bit core: four bytes a step, a quarter of the branches ( flash
/// with wait states pays for each ), the tail a byte at a time.
#[cfg(not(target_pointer_width = "64"))]
fn crc32c_table(mut crc: u32, data: &[u8]) -> u32 {
    let t = &CRC32C_T[0];
    let mut quads = data.chunks_exact(4);
    for q in &mut quads {
        crc = (crc >> 8) ^ t[((crc ^ q[0] as u32) & 0xFF) as usize];
        crc = (crc >> 8) ^ t[((crc ^ q[1] as u32) & 0xFF) as usize];
        crc = (crc >> 8) ^ t[((crc ^ q[2] as u32) & 0xFF) as usize];
        crc = (crc >> 8) ^ t[((crc ^ q[3] as u32) & 0xFF) as usize];
    }
    for &b in quads.remainder() {
        crc = (crc >> 8) ^ t[((crc ^ b as u32) & 0xFF) as usize];
    }
    crc
}

/// The CRC by the tables: eight bytes a step, the tail a byte at a time.
#[cfg(target_pointer_width = "64")]
fn crc32c_table(mut crc: u32, data: &[u8]) -> u32 {
    let t = &CRC32C_T;
    let mut w = data.chunks_exact(8);
    for x in &mut w {
        let lo = crc ^ u32::from_le_bytes([x[0], x[1], x[2], x[3]]);
        crc = t[7][(lo & 0xFF) as usize]
            ^ t[6][((lo >> 8) & 0xFF) as usize]
            ^ t[5][((lo >> 16) & 0xFF) as usize]
            ^ t[4][(lo >> 24) as usize]
            ^ t[3][x[4] as usize]
            ^ t[2][x[5] as usize]
            ^ t[1][x[6] as usize]
            ^ t[0][x[7] as usize];
    }
    for &b in w.remainder() {
        crc = (crc >> 8) ^ t[0][((crc ^ b as u32) & 0xFF) as usize];
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(n: usize, seed: &mut u32) -> alloc::vec::Vec<u8> {
        (0..n)
            .map(|_| {
                *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (*seed >> 24) as u8
            })
            .collect()
    }

    /// The CRC taken back, byte by byte from the end, is the CRC of what is left: tails of 0 to 300 bytes, at every alignment.
    #[test]
    fn back_is_the_crc_of_the_head() {
        let mut seed = 7;
        let data = bytes(1500, &mut seed);
        for start in 0..16 {
            for tail in 0..=300 {
                let len = 900 + start;
                let whole = crc32c(0, &data[start..start + len]);
                let mut c = whole;
                for &b in data[start + len - tail..start + len].iter().rev() {
                    c = crc_back(c, b);
                }
                assert_eq!(c, crc32c(0, &data[start..start + len - tail]), "start {start} tail {tail}");
            }
        }
    }

    /// As the framing takes it: runs hashed whole, then the unconsumed tail of the last one taken back; the head may be in many runs.
    #[test]
    fn back_over_runs() {
        let mut seed = 99;
        for round in 0..200 {
            let data = bytes(2000, &mut seed);
            let cut = 5 + (round * 7) % 1500;
            let tail = round % 301;
            let (a, b) = data.split_at(cut);
            let mut c = crc32c(crc32c(0, a), b);
            for &x in data[data.len() - tail..].iter().rev() {
                c = crc_back(c, x);
            }
            assert_eq!(c, crc32c(0, &data[..data.len() - tail]), "round {round}");
        }
        assert_eq!(crc_back(crc32c(0, b"123456789"), b'9'), crc32c(0, b"12345678"));
    }
}
