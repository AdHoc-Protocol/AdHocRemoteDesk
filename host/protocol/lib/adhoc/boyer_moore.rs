// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Boyer-Moore search of bytes: the headers of the handshake of WebSocket.

use alloc::{vec, vec::Vec};

/// Builds a Boyer-Moore byte-pattern table for `src`.
pub fn boyer_moore_pattern(src: &[u8]) -> Vec<u32> {
    // Short patterns cost less to scan directly than to initialize the alphabet table.
    if src.len() <= 16 {
        let mut ret = vec![0u32; src.len()];
        for i in (0..src.len()).rev() {
            if ret[i] == 0 {
                let ch = src[i];
                let p = ((i as u32) << 8) | ch as u32;
                for ii in (0..=i).rev() {
                    if src[ii] == ch {
                        ret[ii] = p;
                    }
                }
            }
        }
        return ret;
    }
    let mut last = [0u32; 256];
    for (i, &ch) in src.iter().enumerate() {
        last[ch as usize] = ((i as u32) << 8) | ch as u32;
    }
    src.iter().map(|&ch| last[ch as usize]).collect()
}

/// Builds a search table from the low byte of each UTF-16 unit in `src`. For ASCII text these are
/// the original bytes; other units may have the same low byte. An entry is the index of the last
/// occurrence above the low byte: the whole unit there would run into the index.
pub fn boyer_moore_pattern_text(src: &str) -> Vec<u32> {
    if src.is_ascii() {
        return boyer_moore_pattern(src.as_bytes());
    }
    let units: Vec<u16> = src.encode_utf16().collect();
    let len = units.len();
    let mut ret = vec![0u32; len];
    for i in (0..len).rev() {
        if ret[i] == 0 {
            let ch = units[i];
            let p = ((i as u32) << 8) | (ch & 0xFF) as u32;
            for ii in (0..=i).rev() {
                if units[ii] == ch {
                    ret[ii] = p;
                }
            }
        }
    }
    ret
}

/// Returns the first case-sensitive byte match, or -1 when no match exists.
pub fn boyer_moore_case_sensitive(bytes: &[u8], pattern: &[u32]) -> i32 {
    let len = pattern.len();
    if len == 0 {
        return 0; // the empty pattern is found at once
    }
    if bytes.len() < len {
        return -1;
    }
    let max = bytes.len();
    let mut i = 0;
    while i + len <= max {
        let mut found = true;
        for j in (0..len).rev() {
            let p = pattern[j];
            if (p as u8) == bytes[i + j] {
                continue;
            }
            let last = (p >> 8) as usize;
            i += core::cmp::max(1, j.saturating_sub(last));
            found = false;
            break;
        }
        if found {
            return i as i32;
        }
    }
    -1
}

/// Returns the first ASCII case-insensitive byte match, or -1 when no match exists.
pub fn boyer_moore_case_insensitive(bytes: &[u8], pattern: &[u32]) -> i32 {
    let len = pattern.len();
    if len == 0 {
        return 0; // the empty pattern is found at once
    }
    if bytes.len() < len {
        return -1;
    }
    let max = bytes.len();
    let mut i = 0;
    while i + len <= max {
        let mut found = true;
        for j in (0..len).rev() {
            let p = pattern[j];
            let pc = p as u8;
            let bc = bytes[i + j];
            let diff = (pc as i32) - (bc as i32);
            if diff == 0 {
                continue;
            }
            // pc is lowercase pattern char, bc is uppercase input → diff = 32
            if diff == 32 && pc >= b'a' && pc <= b'z' {
                continue;
            }
            // pc is uppercase pattern char, bc is lowercase input → diff = -32
            if diff == -32 && pc >= b'A' && pc <= b'Z' {
                continue;
            }
            let last = (p >> 8) as usize;
            i += core::cmp::max(1, j.saturating_sub(last));
            found = false;
            break;
        }
        if found {
            return i as i32;
        }
    }
    -1
}
