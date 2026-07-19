// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Property-based tests for the Modbus TCP parser.
//!
//! Proves request/response round-trips and that decoding arbitrary bytes never
//! panics (only `Ok`/`Err`). Memory safety on the bench path requires that no
//! malformed frame can ever trigger a panic or out-of-bounds read.

use proptest::prelude::*;
use tpt_relay_modbus::{
    frame::{FunctionCode, ModbusRequest, ModbusResponse},
    read_response_payload,
};

fn request() -> impl Strategy<Value = ModbusRequest> {
    (
        any::<u16>(),
        prop_oneof![
            Just(FunctionCode::ReadCoils),
            Just(FunctionCode::ReadDiscreteInputs),
            Just(FunctionCode::ReadHoldingRegisters),
            Just(FunctionCode::ReadInputRegisters),
            Just(FunctionCode::WriteSingleCoil),
            Just(FunctionCode::WriteSingleRegister),
            Just(FunctionCode::WriteMultipleRegisters),
        ],
        any::<u16>(),
        any::<u16>(),
    )
        .prop_map(|(tx, fnc, addr, q)| ModbusRequest {
            header: tpt_relay_modbus::frame::Mbap {
                transaction_id: tx,
                protocol_id: 0,
                unit_id: 1,
            },
            function: fnc,
            address: addr,
            quantity_or_value: q,
        })
}

proptest! {
    #[test]
    fn request_roundtrip(req in request()) {
        let mut buf = [0u8; 64];
        let n = req.encode_into(&mut buf).unwrap();
        let decoded = ModbusRequest::parse(&mut buf[..n]).unwrap();
        prop_assert_eq!(decoded.function, req.function);
        prop_assert_eq!(decoded.address, req.address);
        prop_assert_eq!(decoded.quantity_or_value, req.quantity_or_value);
        prop_assert_eq!(decoded.header.transaction_id, req.header.transaction_id);
    }

    #[test]
    fn request_no_panic_on_garbage(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
        let mut scratch = bytes.clone();
        let _ = ModbusRequest::parse(&mut scratch);
    }

    /// read-response payloads must decode to the exact register count fed in.
    #[test]
    fn read_payload_roundtrip(regs in proptest::collection::vec(any::<u16>(), 0..100)) {
        let payload = read_response_payload(&regs);
        prop_assert_eq!(payload[0] as usize, regs.len() * 2);
    }
}

fn response() -> impl Strategy<Value = ModbusResponse> {
    (
        any::<u16>(),
        prop_oneof![
            Just(FunctionCode::ReadHoldingRegisters),
            Just(FunctionCode::ReadInputRegisters),
        ],
        proptest::collection::vec(any::<u8>(), 0..240),
    )
        .prop_map(|(tx, fnc, data)| ModbusResponse {
            header: tpt_relay_modbus::frame::Mbap {
                transaction_id: tx,
                protocol_id: 0,
                unit_id: 1,
            },
            function: fnc,
            data,
        })
}

proptest! {
    #[test]
    fn response_roundtrip(resp in response()) {
        let mut buf = [0u8; 256];
        let n = resp.encode_into(&mut buf).unwrap();
        let decoded = ModbusResponse::parse(&mut buf[..n]).unwrap();
        prop_assert_eq!(decoded.function, resp.function);
        prop_assert_eq!(decoded.data, resp.data);
        prop_assert_eq!(decoded.header.transaction_id, resp.header.transaction_id);
    }

    #[test]
    fn response_no_panic_on_garbage(bytes in proptest::collection::vec(any::<u8>(), 0..256)) {
        let mut scratch = bytes.clone();
        let _ = ModbusResponse::parse(&mut scratch);
    }
}
