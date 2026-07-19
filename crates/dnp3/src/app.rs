// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! DNP3 application-layer fragment (request/response) framing.
//!
//! An application fragment is a control byte plus a sequence of object headers
//! and their values. The master sends [`AppRequest`]s (e.g. READ, WRITE);
//! the outstation replies with [`AppResponse`]s carrying the requested points.

use tpt_relay_common::{
    error::{Error, Result},
    transport::ByteBuf,
};

use crate::object::{ObjectHeader, ObjectValue};

/// DNP3 application function codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AppFunction {
    Confirm = 0x00,
    Read = 0x01,
    Write = 0x02,
    Select = 0x03,
    Operate = 0x04,
    Response = 0x81,
    UnsolicitedResponse = 0x82,
}

impl AppFunction {
    pub fn from_u8(v: u8) -> Result<Self> {
        Ok(match v {
            0x00 => AppFunction::Confirm,
            0x01 => AppFunction::Read,
            0x02 => AppFunction::Write,
            0x03 => AppFunction::Select,
            0x04 => AppFunction::Operate,
            0x81 => AppFunction::Response,
            0x82 => AppFunction::UnsolicitedResponse,
            other => {
                return Err(Error::InvalidValue {
                    field: "app fn",
                    value: u64::from(other),
                })
            }
        })
    }
}

/// An application-layer fragment (header + objects).
#[derive(Debug, Clone, PartialEq)]
pub struct AppFragment {
    pub function: AppFunction,
    pub sequence: u8,
    pub objects: Vec<(ObjectHeader, ObjectValue)>,
}

/// A master → outstation request.
pub type AppRequest = AppFragment;

/// An outstation → master response.
pub type AppResponse = AppFragment;

impl AppFragment {
    /// Parse an application fragment from bytes (e.g. a link payload).
    pub fn parse(bytes: &mut [u8]) -> Result<Self> {
        let mut buf = ByteBuf::new(bytes);
        let ctrl = buf.read_u8()?;
        // Preserve the direction bit (bit 7) so Read (0x01) and Response (0x81)
        // decode distinctly; mask only the reserved middle bits.
        let function = AppFunction::from_u8(ctrl & 0x8F)?;
        let sequence = (ctrl >> 4) & 0x0F;
        let mut objects = Vec::new();
        while buf.remaining() >= 3 {
            let group = buf.read_u8()?;
            let variation = buf.read_u8()?;
            let qualifier = buf.read_u8()?;
            // Qualifier 0x00 = 1 octet start, 1 octet count (common case).
            if qualifier != 0x00 && qualifier != 0x01 && qualifier != 0x17 {
                return Err(Error::InvalidValue {
                    field: "qualifier",
                    value: u64::from(qualifier),
                });
            }
            let (start, count) = read_range(&mut buf, qualifier)?;
            let header = ObjectHeader {
                group,
                variation,
                start,
                count,
            };
            header.validate()?;
            let value = read_value(&mut buf, group, variation)?;
            objects.push((header, value));
        }
        Ok(AppFragment {
            function,
            sequence,
            objects,
        })
    }

    /// Encode an application fragment into `out`, returning byte length.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize> {
        if out.is_empty() {
            return Err(Error::InsufficientBytes { needed: 1, have: 0 });
        }
        let mut buf = ByteBuf::new(out);
        let ctrl = (self.function as u8) | ((self.sequence & 0x0F) << 4);
        buf.write_u8(ctrl)?;
        for (h, v) in &self.objects {
            h.validate()?;
            buf.write_u8(h.group)?;
            buf.write_u8(h.variation)?;
            buf.write_u8(0x00)?; // qualifier: 1-byte start + 1-byte count
            buf.write_u8(h.start as u8)?;
            buf.write_u8(h.count as u8)?;
            write_value(&mut buf, *v)?;
        }
        Ok(buf.position())
    }
}

fn read_range(buf: &mut ByteBuf<'_>, qualifier: u8) -> Result<(u16, u16)> {
    match qualifier {
        0x00 | 0x01 => {
            let start = buf.read_u8()? as u16;
            let count = buf.read_u8()? as u16;
            Ok((start, count))
        }
        0x17 => {
            let start = buf.read_u16()?;
            let count = buf.read_u16()?;
            Ok((start, count))
        }
        _ => Err(Error::InvalidValue {
            field: "qualifier",
            value: u64::from(qualifier),
        }),
    }
}

fn read_value(buf: &mut ByteBuf<'_>, group: u8, variation: u8) -> Result<ObjectValue> {
    match (group, variation) {
        (1, _) => {
            let b = buf.read_u8()?;
            let flags = buf.read_u8()?;
            Ok(ObjectValue::BinaryInput(crate::object::BinaryInput {
                value: b != 0,
                flags,
            }))
        }
        (30, _) => {
            let raw = buf.read_u16()?;
            let flags = buf.read_u8()?;
            // Map 16-bit signed scaled value to f64.
            let scaled = i16::from_ne_bytes(raw.to_ne_bytes()) as f64;
            Ok(ObjectValue::AnalogInput(crate::object::AnalogInput {
                value: scaled,
                flags,
            }))
        }
        (12, _) => {
            let _op_type = buf.read_u8()?;
            let _count = buf.read_u8()?;
            let _on_time = buf.read_u16()?;
            let _off_time = buf.read_u16()?;
            let status = buf.read_u8()?;
            Ok(ObjectValue::BinaryOutput(status & 0x01 != 0))
        }
        _ => Err(Error::InvalidValue {
            field: "object value",
            value: u64::from(group) * 100 + u64::from(variation),
        }),
    }
}

fn write_value(buf: &mut ByteBuf<'_>, v: ObjectValue) -> Result<()> {
    match v {
        ObjectValue::BinaryInput(b) => {
            buf.write_u8(u8::from(b.value))?;
            buf.write_u8(b.flags)
        }
        ObjectValue::AnalogInput(a) => {
            let scaled = i16::try_from(a.value as i32).map_err(|_| Error::Overflow {
                field: "analog scaled",
            })?;
            buf.write_u16(scaled as u16)?;
            buf.write_u8(a.flags)
        }
        ObjectValue::BinaryOutput(on) => {
            buf.write_u8(0x00)?; // op type: NUL
            buf.write_u8(0x00)?; // count
            buf.write_u16(0x0000)?; // on-time
            buf.write_u16(0x0000)?; // off-time
            buf.write_u8(u8::from(on))
        }
    }
}
