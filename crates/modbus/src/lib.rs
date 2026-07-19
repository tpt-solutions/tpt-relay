// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Modbus TCP support (legacy device interop).
//!
//! Modbus is the lingua franca of legacy grid devices. This crate implements
//! the MBAP header plus the function codes needed to read/write coils and
//! holding registers from legacy RTUs and meters.

pub mod frame;

pub use frame::{
    read_response_payload, FunctionCode, Mbap, ModbusError, ModbusRequest, ModbusResponse,
};
