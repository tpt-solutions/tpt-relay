// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Modbus TCP frame encoding/decoding (MBAP + PDU).
//!
//! Wire layout (per Modbus Application Protocol spec v1.1b):
//! ```text
//! MBAP:  transaction_id(u16) protocol_id(u16=0) length(u16) unit_id(u8)
//! PDU:   function_code(u8)  data(...)
//! ```

use tpt_relay_common::{
    error::{Error, Result},
    transport::ByteBuf,
};

/// Modbus function codes implemented here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FunctionCode {
    ReadCoils = 0x01,
    ReadDiscreteInputs = 0x02,
    ReadHoldingRegisters = 0x03,
    ReadInputRegisters = 0x04,
    WriteSingleCoil = 0x05,
    WriteSingleRegister = 0x06,
    WriteMultipleRegisters = 0x10,
}

impl FunctionCode {
    pub fn from_u8(v: u8) -> Result<Self> {
        Ok(match v {
            0x01 => FunctionCode::ReadCoils,
            0x02 => FunctionCode::ReadDiscreteInputs,
            0x03 => FunctionCode::ReadHoldingRegisters,
            0x04 => FunctionCode::ReadInputRegisters,
            0x05 => FunctionCode::WriteSingleCoil,
            0x06 => FunctionCode::WriteSingleRegister,
            0x10 => FunctionCode::WriteMultipleRegisters,
            other => {
                return Err(Error::InvalidValue {
                    field: "modbus fn",
                    value: u64::from(other),
                })
            }
        })
    }
}

/// Modbus exception codes (returned with high bit of function set).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ModbusError {
    IllegalFunction = 0x01,
    IllegalDataAddress = 0x02,
    IllegalDataValue = 0x03,
    SlaveDeviceFailure = 0x04,
    Ack = 0x05,
    SlaveBusy = 0x06,
}

/// MBAP header (7 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mbap {
    pub transaction_id: u16,
    pub protocol_id: u16,
    pub unit_id: u8,
}

impl Default for Mbap {
    fn default() -> Self {
        Self {
            transaction_id: 0,
            protocol_id: 0,
            unit_id: 1,
        }
    }
}

/// A Modbus request (master → slave).
#[derive(Debug, Clone, PartialEq)]
pub struct ModbusRequest {
    pub header: Mbap,
    pub function: FunctionCode,
    /// Starting address.
    pub address: u16,
    /// Quantity (coils/registers) or value for single writes.
    pub quantity_or_value: u16,
}

/// A Modbus response (slave → master).
#[derive(Debug, Clone, PartialEq)]
pub struct ModbusResponse {
    pub header: Mbap,
    pub function: FunctionCode,
    pub data: Vec<u8>,
}

impl ModbusRequest {
    /// Encode the request into `out`, returning length.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize> {
        if out.len() < 12 {
            return Err(Error::InsufficientBytes {
                needed: 12,
                have: out.len(),
            });
        }
        let pdu_len = 5u16;
        let mut buf = ByteBuf::new(out);
        buf.write_u16(self.header.transaction_id)?;
        buf.write_u16(self.header.protocol_id)?;
        buf.write_u16(pdu_len)?;
        buf.write_u8(self.header.unit_id)?;
        buf.write_u8(self.function as u8)?;
        buf.write_u16(self.address)?;
        buf.write_u16(self.quantity_or_value)?;
        Ok(buf.position())
    }

    /// Decode a request from `bytes` (full MBAP+PDU).
    pub fn parse(bytes: &mut [u8]) -> Result<Self> {
        let mut buf = ByteBuf::new(bytes);
        let transaction_id = buf.read_u16()?;
        let protocol_id = buf.read_u16()?;
        let _length = buf.read_u16()?;
        let unit_id = buf.read_u8()?;
        let fn_byte = buf.read_u8()?;
        if fn_byte & 0x80 != 0 {
            return Err(Error::Validation(format!(
                "request carries exception bit: code {:#x}",
                fn_byte
            )));
        }
        let function = FunctionCode::from_u8(fn_byte)?;
        let address = buf.read_u16()?;
        let quantity_or_value = buf.read_u16()?;
        Ok(ModbusRequest {
            header: Mbap {
                transaction_id,
                protocol_id,
                unit_id,
            },
            function,
            address,
            quantity_or_value,
        })
    }
}

impl ModbusResponse {
    /// Encode the response. `data` size is bounded so the length field fits u16.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize> {
        let need = 9 + self.data.len();
        if out.len() < need {
            return Err(Error::InsufficientBytes {
                needed: need,
                have: out.len(),
            });
        }
        let pdu_len = u16::try_from(2 + self.data.len()).map_err(|_| Error::Overflow {
            field: "modbus pdu len",
        })?;
        let mut buf = ByteBuf::new(out);
        buf.write_u16(self.header.transaction_id)?;
        buf.write_u16(self.header.protocol_id)?;
        buf.write_u16(pdu_len)?;
        buf.write_u8(self.header.unit_id)?;
        buf.write_u8(self.function as u8)?;
        buf.read_bytes_mut(self.data.len())?
            .copy_from_slice(&self.data);
        Ok(buf.position())
    }

    /// Decode a response from `bytes`.
    pub fn parse(bytes: &mut [u8]) -> Result<Self> {
        let mut buf = ByteBuf::new(bytes);
        let transaction_id = buf.read_u16()?;
        let protocol_id = buf.read_u16()?;
        let _length = buf.read_u16()?;
        let unit_id = buf.read_u8()?;
        let fn_byte = buf.read_u8()?;
        let data = if fn_byte & 0x80 != 0 {
            // Exception response: next byte is the error code.
            let code = buf.read_u8()?;
            return Err(Error::Validation(format!(
                "modbus exception {:#x} on function {:#x}",
                code,
                fn_byte & 0x7F
            )));
        } else {
            buf.peek(buf.remaining())?.to_vec()
        };
        let function = FunctionCode::from_u8(fn_byte)?;
        Ok(ModbusResponse {
            header: Mbap {
                transaction_id,
                protocol_id,
                unit_id,
            },
            function,
            data,
        })
    }
}

/// Build a read-registers response payload (byte-count prefixed).
pub fn read_response_payload(registers: &[u16]) -> Vec<u8> {
    let mut data = Vec::with_capacity(1 + registers.len() * 2);
    data.push((registers.len() * 2) as u8);
    for r in registers {
        data.extend_from_slice(&r.to_be_bytes());
    }
    data
}
