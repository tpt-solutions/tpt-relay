// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Modbus TCP frame tests.

use tpt_relay_modbus::{read_response_payload, FunctionCode, ModbusRequest, ModbusResponse};

#[test]
fn read_holding_request_roundtrip() {
    let req = ModbusRequest {
        header: Default::default(),
        function: FunctionCode::ReadHoldingRegisters,
        address: 0x0000,
        quantity_or_value: 10,
    };
    let mut buf = [0u8; 12];
    let n = req.encode_into(&mut buf).unwrap();
    let decoded = ModbusRequest::parse(&mut buf[..n]).unwrap();
    assert_eq!(decoded.function, FunctionCode::ReadHoldingRegisters);
    assert_eq!(decoded.address, 0);
    assert_eq!(decoded.quantity_or_value, 10);
}

#[test]
fn read_response_roundtrip() {
    let regs = [0x0001u16, 0xFFFE, 0x8000];
    let payload = read_response_payload(&regs);
    let resp = ModbusResponse {
        header: Default::default(),
        function: FunctionCode::ReadHoldingRegisters,
        data: payload,
    };
    let mut buf = [0u8; 64];
    let n = resp.encode_into(&mut buf).unwrap();
    let decoded = ModbusResponse::parse(&mut buf[..n]).unwrap();
    assert_eq!(decoded.data, resp.data);
}
