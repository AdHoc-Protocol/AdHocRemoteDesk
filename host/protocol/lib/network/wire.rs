// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Synchronous in-process transfer from [`BytesSrc`] to [`BytesDst`].
//!
//! [`Wire`] reuses one fixed-size buffer. Call [`Wire::step`] for one source read, or
//! [`Wire::drain`] until the source pauses, becomes drained, or the sink rejects input. The sink
//! consumes each offered slice completely or rejects it; this bridge does not use the
//! partial-consumption methods. A later call can read output newly queued by the source.

use crate::lib::adhoc::{BytesDst, BytesSrc};

/// In-process bridge from a [`BytesSrc`] to a [`BytesDst`].
pub struct Wire {
    /// Source read by each transfer step.
    src: Box<dyn BytesSrc>,
    /// The destination for bytes.
    dst: Box<dyn BytesDst>,
    /// Fixed-size scratch buffer reused for every transfer.
    buffer: Box<[u8]>,
}

impl Wire {
    /// Creates a bridge with one reusable buffer of `buffer_size.max(16)` bytes. Each step requests
    /// at most the length of that buffer from the source.
    pub fn new(
        src: Box<dyn BytesSrc>,
        dst: Box<dyn BytesDst>,
        buffer_size: usize,
    ) -> Self {
        Self {
            src,
            dst,
            buffer: vec![0u8; buffer_size.max(16)].into_boxed_slice(),
        }
    }

    /// Performs one source read and offers any returned bytes to the sink.
    ///
    /// Returns `(bytes_read, active)`. A zero read keeps the bridge active; a negative read or sink
    /// rejection returns `active = false`. `bytes_read` includes bytes offered to a sink that
    /// rejected them, so it is not a count of successfully consumed bytes.
    pub fn step(&mut self) -> (usize, bool) {
        let r = self.src.read(&mut self.buffer);
        let n = r.max(0) as usize;
        // the buffer is the wire's own: the sink may decode in it (framing writes the 0xFF a block
        // implies), no copy
        if n > 0 && !self.dst.on_bytes_mut(&mut self.buffer[..n]) {
            // Sink rejected the bytes (protocol error / forced close).
            return (n, false);
        }
        (n, 0 <= r)
    }

    /// Transfers bytes until the source pauses or is drained, or the sink rejects a slice. Returns
    /// the total bytes read from the source, including a final rejected slice.
    pub fn drain(&mut self) -> usize {
        let mut total = 0usize;
        loop {
            let (n, alive) = self.step();
            total += n;
            if !alive {
                return total;
            }
            if n == 0 {
                // Return control while output is pending, avoiding a busy loop.
                return total;
            }
        }
    }
}
