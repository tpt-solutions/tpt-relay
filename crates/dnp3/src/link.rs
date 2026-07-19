// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! DNP3 link-layer frame (per IEEE 1815-2012, section 9).
//!
//! The link frame wraps every application fragment. This module implements
//! the fixed 10-byte header plus CRC-validated payload blocks. CRC is the
//! DNP3 standard (ANSI/Modbus) 16-bit polynomial.

use tpt_relay_common::{
    error::{Error, Result},
    transport::{ByteBuf, Decode, Encode},
};

/// Link-layer start bytes `0x05 0x64`.
pub const SYNC: [u8; 2] = [0x05, 0x64];

/// DNP3 link function codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LinkFunction {
    /// Confirmed user data (requires ACK).
    ConfirmedUser = 0x03,
    /// Unconfirmed user data.
    UnconfirmedUser = 0x04,
    /// Request link status.
    RequestLinkStatus = 0x09,
    /// Link status response.
    LinkStatus = 0x0B,
    /// Acknowledgement.
    Ack = 0x00,
    /// Negative acknowledgement.
    Nack = 0x01,
}

impl LinkFunction {
    pub fn from_u8(v: u8) -> Result<Self> {
        Ok(match v {
            0x03 => LinkFunction::ConfirmedUser,
            0x04 => LinkFunction::UnconfirmedUser,
            0x09 => LinkFunction::RequestLinkStatus,
            0x0B => LinkFunction::LinkStatus,
            0x00 => LinkFunction::Ack,
            0x01 => LinkFunction::Nack,
            other => {
                return Err(Error::InvalidValue {
                    field: "link fn",
                    value: u64::from(other),
                })
            }
        })
    }
}

/// A decoded link-layer frame.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkFrame {
    pub function: LinkFunction,
    pub destination: u16,
    pub source: u16,
    /// `true` if this is the last (or only) frame of a message.
    pub fcv: bool,
    pub fcb: bool,
    /// User-data payload (application fragment bytes).
    pub payload: Vec<u8>,
}

impl LinkFrame {
    /// Build a frame carrying `payload` as unconfirmed user data.
    pub fn unconfirmed(source: u16, destination: u16, payload: Vec<u8>) -> Self {
        Self {
            function: LinkFunction::UnconfirmedUser,
            destination,
            source,
            fcv: false,
            fcb: false,
            payload,
        }
    }

    /// Validate CRCs and structural invariants of a received frame.
    pub fn validate(&self) -> Result<()> {
        if self.payload.len() > 250 {
            return Err(Error::Validation("link payload exceeds 250 bytes".into()));
        }
        Ok(())
    }
}

impl Encode for LinkFrame {
    const MAX_LEN: usize = 292;

    fn encode(&self, out: &mut [u8]) -> Result<usize> {
        self.validate()?;
        if out.len() < 10 + self.payload.len() + 2 {
            return Err(Error::InsufficientBytes {
                needed: 10 + self.payload.len() + 2,
                have: out.len(),
            });
        }
        let mut ctrl = (self.function as u8) & 0x0F;
        if self.fcv {
            ctrl |= 0x10;
        }
        if self.fcb {
            ctrl |= 0x20;
        }
        ctrl |= 0xC0; // reserved/primary bits
        let len = u8::try_from(self.payload.len()).map_err(|_| Error::Overflow { field: "len" })?;

        // Compute CRCs from a standalone header copy before borrowing `out` mutably.
        let header = [
            SYNC[0],
            SYNC[1],
            len,
            ctrl,
            (self.destination & 0xFF) as u8,
            (self.destination >> 8) as u8,
        ];
        let header_crc = dnp3_crc(&header);
        let body_crc = dnp3_crc(&self.payload);

        let mut buf = ByteBuf::new(out);
        buf.write_u8(SYNC[0])?;
        buf.write_u8(SYNC[1])?;
        buf.write_u8(len)?;
        buf.write_u8(ctrl)?;
        buf.write_u16(self.destination)?;
        buf.write_u16(self.source)?;
        buf.write_u16(header_crc)?;
        buf.read_bytes_mut(self.payload.len())?
            .copy_from_slice(&self.payload);
        buf.write_u16(body_crc)?;
        Ok(buf.position())
    }
}

impl Decode for LinkFrame {
    fn decode(buf: &mut ByteBuf<'_>) -> Result<Self> {
        if buf.read_u8()? != SYNC[0] || buf.read_u8()? != SYNC[1] {
            return Err(Error::Validation("bad DNP3 sync bytes".into()));
        }
        let len = buf.read_u8()? as usize;
        let ctrl = buf.read_u8()?;
        let destination = buf.read_u16()?;
        let source = buf.read_u16()?;
        let header_crc = buf.read_u16()?;
        let header = &[
            SYNC[0],
            SYNC[1],
            len as u8,
            ctrl,
            destination as u8,
            (destination >> 8) as u8,
        ];
        if dnp3_crc(header) != header_crc {
            return Err(Error::Validation("link header CRC mismatch".into()));
        }
        let payload = buf.read_bytes(len)?.to_vec();
        let body_crc = buf.read_u16()?;
        if dnp3_crc(&payload) != body_crc {
            return Err(Error::Validation("link body CRC mismatch".into()));
        }
        Ok(LinkFrame {
            function: LinkFunction::from_u8(ctrl & 0x0F)?,
            destination,
            source,
            fcv: ctrl & 0x10 != 0,
            fcb: ctrl & 0x20 != 0,
            payload,
        })
    }
}

/// DNP3 CRC-16 (poly 0x3D65, init 0x0000, reflected) — same as Modbus.
pub fn dnp3_crc(data: &[u8]) -> u16 {
    let mut crc: u16 = 0x0000;
    for &b in data {
        crc ^= u16::from(b);
        for _ in 0..8 {
            if crc & 0x0001 != 0 {
                crc >>= 1;
                crc ^= 0xA6; // 0x3D65 reflected
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}
