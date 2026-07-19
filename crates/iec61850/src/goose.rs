// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! GOOSE (IEC 61850-8-1) message model.
//!
//! GOOSE carries status/value changes of a set of data attributes as a
//! multicast frame on the station bus. It is the primary fast-trip path:
//! receivers must act on a GOOSE within milliseconds. The wire format here is
//! a faithful, simplified encoding of the ASN.1/BER structure used on the wire,
//! sufficient for simulation and bench testing.

use tpt_relay_common::{
    error::{Error, Result},
    transport::{ByteBuf, Decode, Encode},
    ByteBuf as _Buf,
};

/// Ethernet multicast destination MAC for GOOSE (IEC 61850 default range).
pub const GOOSE_MULTICAST_BASE: [u8; 3] = [0x01, 0x0C, 0xCD];

/// Maximum GOOSE payload size (AppID frame limit per 8-1).
pub const GOOSE_MAX_PDU: usize = 1492;

/// A single GOOSE message. `datset` identifies the published dataset; `st_num`
/// increments on every state change (critical for de-duplication at receivers).
#[derive(Debug, Clone, PartialEq)]
pub struct GooseMessage {
    /// GOOSE control block reference, e.g. `IED1/LLN0$GO$gcb1`.
    pub go_cb_ref: String,
    /// Time-allowed-late value in milliseconds (configured, not measured here).
    pub t_allowed_late_ms: u32,
    /// Dataset reference, e.g. `IED1/LLN0$DS$trip`.
    pub datset: String,
    /// GOOSE identifier string.
    pub go_id: String,
    /// Status number — increments on every data change.
    pub st_num: u32,
    /// Sequence number — increments on every re-transmission.
    pub sq_num: u32,
    /// Test flag — must be ignored by protection logic in production.
    pub test: bool,
    /// Configuration revision.
    pub conf_rev: u32,
    /// `true` if the dataset contains at least one value.
    pub nds_com: bool,
    /// Number of dataset entries carried.
    pub num_entries: u16,
    /// Encoded dataset entries (opaque to the transport layer).
    pub entries: Vec<GooseEntry>,
}

/// One dataset entry: a named attribute with a typed value.
#[derive(Debug, Clone, PartialEq)]
pub struct GooseEntry {
    pub name: String,
    pub value: GooseValue,
}

/// Typed value carried inside a GOOSE dataset entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GooseValue {
    Bool(bool),
    Int32(i32),
    Float32(f32),
    /// Quality word packed as `u8` (mapping of [`tpt_relay_common::Quality`]).
    Quality(u8),
}

impl GooseMessage {
    /// Validate the message against basic GOOSE invariants.
    pub fn validate(&self) -> Result<()> {
        if self.st_num == 0 && self.sq_num == 0 {
            return Err(Error::Validation(
                "GOOSE st_num/sq_num must not both be zero".into(),
            ));
        }
        if self.entries.len() != usize::from(self.num_entries) {
            return Err(Error::Validation(
                "num_entries does not match entries.len()".into(),
            ));
        }
        Ok(())
    }

    /// Whether this message represents a *new* state (as opposed to a
    /// re-transmission), used by receivers to avoid double-tripping.
    pub fn is_new_state(&self, last: &GooseState) -> bool {
        self.st_num != last.st_num
    }
}

/// Receiver-side de-duplication state for a single GOOSE control block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GooseState {
    pub st_num: u32,
    pub sq_num: u32,
}

impl Encode for GooseMessage {
    const MAX_LEN: usize = GOOSE_MAX_PDU;

    fn encode(&self, out: &mut [u8]) -> Result<usize> {
        if out.len() < GOOSE_MAX_PDU {
            return Err(Error::InsufficientBytes {
                needed: GOOSE_MAX_PDU,
                have: out.len(),
            });
        }
        let mut buf = _Buf::new(out);
        // Simplified BER-ish framing: length-prefixed string fields then entries.
        write_str(&mut buf, &self.go_cb_ref)?;
        write_str(&mut buf, &self.datset)?;
        write_str(&mut buf, &self.go_id)?;
        buf.write_u32(self.t_allowed_late_ms)?;
        buf.write_u32(self.st_num)?;
        buf.write_u32(self.sq_num)?;
        buf.write_u8(u8::from(self.test))?;
        buf.write_u32(self.conf_rev)?;
        buf.write_u8(u8::from(self.nds_com))?;
        buf.write_u16(self.num_entries)?;
        for e in &self.entries {
            write_str(&mut buf, &e.name)?;
            encode_value(&mut buf, e.value)?;
        }
        Ok(buf.position())
    }
}

impl Decode for GooseMessage {
    fn decode(buf: &mut ByteBuf<'_>) -> Result<Self> {
        let go_cb_ref = read_str(buf)?;
        let datset = read_str(buf)?;
        let go_id = read_str(buf)?;
        let t_allowed_late_ms = buf.read_u32()?;
        let st_num = buf.read_u32()?;
        let sq_num = buf.read_u32()?;
        let test = buf.read_u8()? != 0;
        let conf_rev = buf.read_u32()?;
        let nds_com = buf.read_u8()? != 0;
        let num_entries = buf.read_u16()?;
        let mut entries = Vec::with_capacity(usize::from(num_entries));
        for _ in 0..num_entries {
            let name = read_str(buf)?;
            let value = decode_value(buf)?;
            entries.push(GooseEntry { name, value });
        }
        let msg = GooseMessage {
            go_cb_ref,
            datset,
            go_id,
            t_allowed_late_ms,
            st_num,
            sq_num,
            test,
            conf_rev,
            nds_com,
            num_entries,
            entries,
        };
        msg.validate()?;
        Ok(msg)
    }
}

fn write_str(buf: &mut ByteBuf<'_>, s: &str) -> Result<usize> {
    let bytes = s.as_bytes();
    buf.write_u16(u16::try_from(bytes.len()).map_err(|_| Error::Overflow { field: "str len" })?)?;
    let pos = buf.position();
    let n = bytes.len();
    let slice = buf.read_bytes_mut(n)?;
    slice.copy_from_slice(bytes);
    Ok(pos + n)
}

fn read_str(buf: &mut ByteBuf<'_>) -> Result<String> {
    let len = buf.read_u16()? as usize;
    let raw = buf.read_bytes(len)?;
    std::str::from_utf8(raw)
        .map(|s| s.to_string())
        .map_err(Error::from)
}

fn encode_value(buf: &mut ByteBuf<'_>, v: GooseValue) -> Result<()> {
    match v {
        GooseValue::Bool(b) => {
            buf.write_u8(1)?;
            buf.write_u8(u8::from(b))
        }
        GooseValue::Int32(i) => {
            buf.write_u8(2)?;
            buf.write_u32(i as u32)
        }
        GooseValue::Float32(f) => {
            buf.write_u8(3)?;
            buf.write_u32(f.to_bits())
        }
        GooseValue::Quality(q) => {
            buf.write_u8(4)?;
            buf.write_u8(q)
        }
    }
}

fn decode_value(buf: &mut ByteBuf<'_>) -> Result<GooseValue> {
    match buf.read_u8()? {
        1 => Ok(GooseValue::Bool(buf.read_u8()? != 0)),
        2 => Ok(GooseValue::Int32(buf.read_u32()? as i32)),
        3 => Ok(GooseValue::Float32(f32::from_bits(buf.read_u32()?))),
        4 => Ok(GooseValue::Quality(buf.read_u8()?)),
        tag => Err(Error::InvalidValue {
            field: "goose value tag",
            value: u64::from(tag),
        }),
    }
}
