// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! MMS (IEC 61850-8-1 / ISO 9506) client/server basics.
//!
//! MMS is the client/server (TCP, port 102) companion to GOOSE: it carries
//! slower, confirmed interactions — reading/writing IED variables, reporting,
//! and control — over an association. The full ASN.1/BER encoding of MMS is
//! large; this module implements a **faithful, simplified** subset sufficient
//! for simulation and bench testing:
//!
//! * Association establishment/termination (via [`MmsPdu::InitiateRequest`] /
//!   [`MmsPdu::InitiateResponse`]).
//! * Confirmed `Read` and `Write` of named variables (`GetVariable` /
//!   `SetVariable`).
//! * A minimal [`MmsServer`] state machine that services requests against a
//!   key/value variable table.
//!
//! Wire encoding reuses the bounded [`ByteBuf`] reader/writer so parsing is
//! `unsafe`-free and out-of-bounds is impossible.

use tpt_relay_common::{
    error::{Error, Result},
    transport::{ByteBuf, Decode, Encode},
};

/// MMS runs over ISO TP0/TCP; this is the de-facto TCP port (IEC 61850 default).
pub const MMS_TCP_PORT: u16 = 102;

/// TPKT (RFC 1006) header length: version(1) + reserved(1) + length(2).
pub const TPKT_HEADER_LEN: usize = 4;

/// Maximum MMS PDU (after the TPKT header). Bounded so callers can pre-allocate.
pub const MMS_MAX_PDU: usize = 1500 - TPKT_HEADER_LEN;

/// A single named variable value exchanged over MMS.
#[derive(Debug, Clone, PartialEq)]
pub enum MmsValue {
    Bool(bool),
    Int32(i32),
    Float32(f32),
    /// Opaque string (e.g. a domain/name reference).
    VisibleString(String),
}

/// A confirmed-service request issued by an MMS client.
#[derive(Debug, Clone, PartialEq)]
pub enum MmsRequest {
    /// Establish an association (renegotiate nothing fancy in this subset).
    Initiate {
        /// Calling-authentication / context name hint (informational).
        context: String,
    },
    /// Read the variable identified by `name`.
    GetVariable { name: String },
    /// Write `value` to the variable identified by `name`.
    SetVariable { name: String, value: MmsValue },
    /// Close the association cleanly.
    Conclude,
}

/// The server's reply to a [`MmsRequest`].
#[derive(Debug, Clone, PartialEq)]
pub enum MmsResponse {
    /// Association accepted.
    InitiateConfirm { max_pdu: u16 },
    /// Successful read, carrying the value.
    GetVariable { value: MmsValue },
    /// Successful write.
    SetVariable,
    /// Association closed.
    ConcludeConfirm,
    /// Service failure with a reason code (ISO 9506 `ServiceError` analogue).
    Error { code: u8, reason: String },
}

/// Top-level MMS PDU wrapper carrying a request or response.
#[derive(Debug, Clone, PartialEq)]
pub struct MmsPdu {
    pub invoke_id: u32,
    pub kind: MmsPduKind,
}

/// Whether a [`MmsPdu`] is a client request or a server response.
#[derive(Debug, Clone, PartialEq)]
pub enum MmsPduKind {
    Request(MmsRequest),
    Response(MmsResponse),
}

impl MmsPdu {
    /// Validate basic PDU invariants.
    pub fn validate(&self) -> Result<()> {
        if self.invoke_id == 0 {
            return Err(Error::Validation("invoke_id must be non-zero".into()));
        }
        Ok(())
    }
}

impl Encode for MmsPdu {
    const MAX_LEN: usize = MMS_MAX_PDU;

    fn encode(&self, out: &mut [u8]) -> Result<usize> {
        if out.len() < MMS_MAX_PDU {
            return Err(Error::InsufficientBytes {
                needed: MMS_MAX_PDU,
                have: out.len(),
            });
        }
        self.validate()?;
        let mut buf = ByteBuf::new(out);
        buf.write_u8(match self.kind {
            MmsPduKind::Request(_) => 0x01,
            MmsPduKind::Response(_) => 0x02,
        })?;
        buf.write_u32(self.invoke_id)?;
        match &self.kind {
            MmsPduKind::Request(req) => encode_request(&mut buf, req)?,
            MmsPduKind::Response(resp) => encode_response(&mut buf, resp)?,
        }
        Ok(buf.position())
    }
}

impl Decode for MmsPdu {
    fn decode(buf: &mut ByteBuf<'_>) -> Result<Self> {
        let tag = buf.read_u8()?;
        let invoke_id = buf.read_u32()?;
        let kind = match tag {
            0x01 => MmsPduKind::Request(decode_request(buf)?),
            0x02 => MmsPduKind::Response(decode_response(buf)?),
            other => {
                return Err(Error::InvalidValue {
                    field: "mms pdu tag",
                    value: u64::from(other),
                })
            }
        };
        let pdu = MmsPdu { invoke_id, kind };
        pdu.validate()?;
        Ok(pdu)
    }
}

fn encode_request(buf: &mut ByteBuf<'_>, req: &MmsRequest) -> Result<()> {
    match req {
        MmsRequest::Initiate { context } => {
            buf.write_u8(0x10)?;
            write_str(buf, context)
        }
        MmsRequest::GetVariable { name } => {
            buf.write_u8(0x11)?;
            write_str(buf, name)
        }
        MmsRequest::SetVariable { name, value } => {
            buf.write_u8(0x12)?;
            write_str(buf, name)?;
            encode_value(buf, value)
        }
        MmsRequest::Conclude => {
            buf.write_u8(0x13)?;
            Ok(())
        }
    }
}

fn decode_request(buf: &mut ByteBuf<'_>) -> Result<MmsRequest> {
    match buf.read_u8()? {
        0x10 => Ok(MmsRequest::Initiate {
            context: read_str(buf)?,
        }),
        0x11 => Ok(MmsRequest::GetVariable {
            name: read_str(buf)?,
        }),
        0x12 => {
            let name = read_str(buf)?;
            let value = decode_value(buf)?;
            Ok(MmsRequest::SetVariable { name, value })
        }
        0x13 => Ok(MmsRequest::Conclude),
        other => Err(Error::InvalidValue {
            field: "mms request op",
            value: u64::from(other),
        }),
    }
}

fn encode_response(buf: &mut ByteBuf<'_>, resp: &MmsResponse) -> Result<()> {
    match resp {
        MmsResponse::InitiateConfirm { max_pdu } => {
            buf.write_u8(0x20)?;
            buf.write_u16(*max_pdu)
        }
        MmsResponse::GetVariable { value } => {
            buf.write_u8(0x21)?;
            encode_value(buf, value)
        }
        MmsResponse::SetVariable => {
            buf.write_u8(0x22)?;
            Ok(())
        }
        MmsResponse::ConcludeConfirm => {
            buf.write_u8(0x23)?;
            Ok(())
        }
        MmsResponse::Error { code, reason } => {
            buf.write_u8(0x2F)?;
            buf.write_u8(*code)?;
            write_str(buf, reason)
        }
    }
}

fn decode_response(buf: &mut ByteBuf<'_>) -> Result<MmsResponse> {
    match buf.read_u8()? {
        0x20 => Ok(MmsResponse::InitiateConfirm {
            max_pdu: buf.read_u16()?,
        }),
        0x21 => Ok(MmsResponse::GetVariable {
            value: decode_value(buf)?,
        }),
        0x22 => Ok(MmsResponse::SetVariable),
        0x23 => Ok(MmsResponse::ConcludeConfirm),
        0x2F => {
            let code = buf.read_u8()?;
            let reason = read_str(buf)?;
            Ok(MmsResponse::Error { code, reason })
        }
        other => Err(Error::InvalidValue {
            field: "mms response op",
            value: u64::from(other),
        }),
    }
}

fn encode_value(buf: &mut ByteBuf<'_>, v: &MmsValue) -> Result<()> {
    match v {
        MmsValue::Bool(b) => {
            buf.write_u8(1)?;
            buf.write_u8(u8::from(*b))
        }
        MmsValue::Int32(i) => {
            buf.write_u8(2)?;
            buf.write_u32(*i as u32)
        }
        MmsValue::Float32(f) => {
            buf.write_u8(3)?;
            buf.write_u32(f.to_bits())
        }
        MmsValue::VisibleString(s) => {
            buf.write_u8(4)?;
            write_str(buf, s)
        }
    }
}

fn decode_value(buf: &mut ByteBuf<'_>) -> Result<MmsValue> {
    match buf.read_u8()? {
        1 => Ok(MmsValue::Bool(buf.read_u8()? != 0)),
        2 => Ok(MmsValue::Int32(buf.read_u32()? as i32)),
        3 => Ok(MmsValue::Float32(f32::from_bits(buf.read_u32()?))),
        4 => Ok(MmsValue::VisibleString(read_str(buf)?)),
        tag => Err(Error::InvalidValue {
            field: "mms value tag",
            value: u64::from(tag),
        }),
    }
}

fn write_str(buf: &mut ByteBuf<'_>, s: &str) -> Result<()> {
    let bytes = s.as_bytes();
    buf.write_u16(u16::try_from(bytes.len()).map_err(|_| Error::Overflow {
        field: "mms str len",
    })?)?;
    let slice = buf.read_bytes_mut(bytes.len())?;
    slice.copy_from_slice(bytes);
    Ok(())
}

fn read_str(buf: &mut ByteBuf<'_>) -> Result<String> {
    let len = buf.read_u16()? as usize;
    let raw = buf.read_bytes(len)?;
    std::str::from_utf8(raw)
        .map(|s| s.to_string())
        .map_err(Error::from)
}

/// A minimal MMS server: a key/value variable table serviceable over
/// [`MmsPdu`] requests. Intended for simulation and bench testing only.
#[derive(Debug, Default)]
pub struct MmsServer {
    variables: std::collections::HashMap<String, MmsValue>,
    associated: bool,
}

impl MmsServer {
    /// Create an empty server (no association).
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed a variable for testing/bench harness bring-up.
    pub fn insert(&mut self, name: impl Into<String>, value: MmsValue) {
        self.variables.insert(name.into(), value);
    }

    /// Whether an association is currently established.
    pub fn is_associated(&self) -> bool {
        self.associated
    }

    /// Service one request, producing the response PDU. Pure/allocation-light;
    /// no network I/O is performed here so it is trivially unit-testable.
    pub fn service(&mut self, req: &MmsPdu) -> MmsPdu {
        let invoke_id = req.invoke_id;
        let kind = match &req.kind {
            MmsPduKind::Request(request) => respond_to(self, request),
            MmsPduKind::Response(_) => MmsResponse::Error {
                code: 0x01,
                reason: "unexpected server response".into(),
            },
        };
        MmsPdu {
            invoke_id,
            kind: MmsPduKind::Response(kind),
        }
    }
}

fn respond_to(server: &mut MmsServer, req: &MmsRequest) -> MmsResponse {
    match req {
        MmsRequest::Initiate { .. } => {
            server.associated = true;
            MmsResponse::InitiateConfirm {
                max_pdu: MMS_MAX_PDU as u16,
            }
        }
        MmsRequest::GetVariable { name } => match server.variables.get(name) {
            Some(v) => MmsResponse::GetVariable { value: v.clone() },
            None => MmsResponse::Error {
                code: 0x10,
                reason: format!("unknown variable `{name}`"),
            },
        },
        MmsRequest::SetVariable { name, value } => {
            server.variables.insert(name.clone(), value.clone());
            MmsResponse::SetVariable
        }
        MmsRequest::Conclude => {
            server.associated = false;
            MmsResponse::ConcludeConfirm
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(pdu: &MmsPdu) -> MmsPdu {
        let mut buf = [0u8; MmsPdu::MAX_LEN];
        let n = pdu.encode(&mut buf).unwrap();
        let mut read = ByteBuf::new(&mut buf[..n]);
        MmsPdu::decode(&mut read).unwrap()
    }

    #[test]
    fn initiate_confirm_roundtrip() {
        let pdu = MmsPdu {
            invoke_id: 1,
            kind: MmsPduKind::Request(MmsRequest::Initiate {
                context: "tpt-relay".into(),
            }),
        };
        assert_eq!(roundtrip(&pdu), pdu);
    }

    #[test]
    fn get_set_roundtrip() {
        let get = MmsPdu {
            invoke_id: 2,
            kind: MmsPduKind::Request(MmsRequest::GetVariable {
                name: "MMXU1.Vol".into(),
            }),
        };
        let set = MmsPdu {
            invoke_id: 3,
            kind: MmsPduKind::Request(MmsRequest::SetVariable {
                name: "CSWI1.Pos".into(),
                value: MmsValue::Bool(true),
            }),
        };
        assert_eq!(roundtrip(&get), get);
        assert_eq!(roundtrip(&set), set);
    }

    #[test]
    fn server_service_flow() {
        let mut server = MmsServer::new();
        assert!(!server.is_associated());

        let init = MmsPdu {
            invoke_id: 1,
            kind: MmsPduKind::Request(MmsRequest::Initiate {
                context: "bench".into(),
            }),
        };
        let resp = server.service(&init);
        assert!(server.is_associated());
        assert_eq!(
            resp.kind,
            MmsPduKind::Response(MmsResponse::InitiateConfirm {
                max_pdu: MMS_MAX_PDU as u16
            })
        );

        let set = MmsPdu {
            invoke_id: 2,
            kind: MmsPduKind::Request(MmsRequest::SetVariable {
                name: "CSWI1.Pos".into(),
                value: MmsValue::Bool(true),
            }),
        };
        assert_eq!(
            server.service(&set).kind,
            MmsPduKind::Response(MmsResponse::SetVariable)
        );

        let get = MmsPdu {
            invoke_id: 3,
            kind: MmsPduKind::Request(MmsRequest::GetVariable {
                name: "CSWI1.Pos".into(),
            }),
        };
        assert_eq!(
            server.service(&get).kind,
            MmsPduKind::Response(MmsResponse::GetVariable {
                value: MmsValue::Bool(true)
            })
        );

        let conclude = MmsPdu {
            invoke_id: 4,
            kind: MmsPduKind::Request(MmsRequest::Conclude),
        };
        server.service(&conclude);
        assert!(!server.is_associated());
    }

    #[test]
    fn zero_invoke_id_rejected() {
        let pdu = MmsPdu {
            invoke_id: 0,
            kind: MmsPduKind::Request(MmsRequest::Conclude),
        };
        assert!(pdu.validate().is_err());
    }
}
