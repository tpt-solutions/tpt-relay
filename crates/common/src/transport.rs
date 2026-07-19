// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Bounded byte buffer utilities for safe protocol parsing.
//!
//! All protocol decoders read from a [`ByteBuf`], a fixed-capacity buffer that
//! tracks a read cursor. This makes out-of-bounds reads impossible without
//! panicking and avoids `unsafe` pointer arithmetic. The buffer size is bounded
//! by a protocol-specific `MAX` constant at the call site.

use crate::error::{Error, Result};

/// A cursor-based view over a byte slice.
#[derive(Debug)]
pub struct ByteBuf<'a> {
    data: &'a mut [u8],
    pos: usize,
    /// Original length of the slice (read cursor may not grow beyond it).
    len: usize,
}

impl<'a> ByteBuf<'a> {
    /// Wrap `data` for reading/writing, starting at offset 0.
    pub fn new(data: &'a mut [u8]) -> Self {
        let len = data.len();
        Self { data, pos: 0, len }
    }

    /// Bytes remaining to be read.
    pub fn remaining(&self) -> usize {
        self.len.saturating_sub(self.pos)
    }

    /// Current absolute read offset.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Ensure at least `n` bytes remain, returning `InsufficientBytes` otherwise.
    pub fn ensure(&self, n: usize) -> Result<()> {
        if self.remaining() < n {
            return Err(Error::InsufficientBytes {
                needed: n,
                have: self.remaining(),
            });
        }
        Ok(())
    }

    /// Read a single byte and advance.
    pub fn read_u8(&mut self) -> Result<u8> {
        self.ensure(1)?;
        let b = self.data[self.pos];
        self.pos += 1;
        Ok(b)
    }

    /// Read a big-endian `u16` and advance.
    pub fn read_u16(&mut self) -> Result<u16> {
        self.ensure(2)?;
        let b0 = u16::from(self.data[self.pos]);
        let b1 = u16::from(self.data[self.pos + 1]);
        self.pos += 2;
        Ok((b0 << 8) | b1)
    }

    /// Read a big-endian `u32` and advance.
    pub fn read_u32(&mut self) -> Result<u32> {
        self.ensure(4)?;
        let mut v = 0u32;
        for i in 0..4 {
            v = (v << 8) | u32::from(self.data[self.pos + i]);
        }
        self.pos += 4;
        Ok(v)
    }

    /// Read exactly `n` bytes as a slice and advance.
    pub fn read_bytes(&mut self, n: usize) -> Result<&[u8]> {
        self.ensure(n)?;
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    /// Peek (without advancing) `n` bytes.
    pub fn peek(&self, n: usize) -> Result<&[u8]> {
        self.ensure(n)?;
        Ok(&self.data[self.pos..self.pos + n])
    }

    /// Write a single byte (caller must ensure capacity).
    pub fn write_u8(&mut self, b: u8) -> Result<()> {
        self.ensure(1)?;
        let slot = &mut self.data[self.pos];
        *slot = b;
        self.pos += 1;
        Ok(())
    }

    /// Write a big-endian `u16` (caller must ensure capacity).
    pub fn write_u16(&mut self, v: u16) -> Result<()> {
        self.ensure(2)?;
        self.data[self.pos] = (v >> 8) as u8;
        self.data[self.pos + 1] = v as u8;
        self.pos += 2;
        Ok(())
    }

    /// Write a big-endian `u32` (caller must ensure capacity).
    pub fn write_u32(&mut self, v: u32) -> Result<()> {
        self.ensure(4)?;
        for i in 0..4 {
            self.data[self.pos + i] = (v >> (24 - 8 * i)) as u8;
        }
        self.pos += 4;
        Ok(())
    }

    /// Return a mutable slice of the next `n` bytes for in-place writes.
    pub fn read_bytes_mut(&mut self, n: usize) -> Result<&mut [u8]> {
        self.ensure(n)?;
        let s = &mut self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
}

/// Trait for types that can serialize themselves into a writer with a bounded
/// size. Implementors must guarantee they never exceed `MAX_LEN` bytes so that
/// callers can pre-allocate fixed buffers — important for no-alloc RTOS targets.
pub trait Encode {
    /// Maximum encoded length in bytes.
    const MAX_LEN: usize;
    /// Encode `self` into `out`, returning the number of bytes written.
    ///
    /// # Errors
    /// Returns [`Error::Overflow`] if `out` is too small.
    fn encode(&self, out: &mut [u8]) -> Result<usize>;
}

/// Trait for types decodable from a [`ByteBuf`].
pub trait Decode: Sized {
    /// Decode `self` from `buf`.
    ///
    /// # Errors
    /// Returns a protocol error on malformed input.
    fn decode(buf: &mut ByteBuf<'_>) -> Result<Self>;
}
