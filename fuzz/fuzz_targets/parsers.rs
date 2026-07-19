// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Fuzz target: feed arbitrary bytes to every protocol decoder.
//!
//! Goal: prove memory safety of the parser surface. Decoders must never panic
//! and must always return `Ok` or a typed `Error` — never read out of bounds,
//! never invoke `unsafe`. The property tests in each crate's `tests/prop.rs`
//! prove the same invariant on the stable toolchain; this target runs the same
//! decoders under libFuzzer to search for inputs that violate it.
//!
//! Run with:
//! ```text
//! cargo +nightly fuzz run parsers
//! ```
//! (nightly is required only for `cargo fuzz`; the workspace's pinned MSRV is
//! used for everything else.)

#![no_main]

use libfuzzer_sys::fuzz_target;
use tpt_relay_common::transport::{ByteBuf, Decode};

fuzz_target!(|data: Vec<u8>| {
    // IEC 61850 — GOOSE and MMS PDUs accept owned buffers.
    if let Ok(mut buf) = Ok(ByteBuf::new(&mut data.clone())) {
        let _ = tpt_relay_iec61850::GooseMessage::decode(&mut buf);
        let _ = tpt_relay_iec61850::MmsPdu::decode(&mut buf);
    }

    // DNP3 — link frame (Decode) and application fragment (parse on a slice).
    let mut owned = data.clone();
    let mut buf = ByteBuf::new(&mut owned);
    let _ = tpt_relay_dnp3::link::LinkFrame::decode(&mut buf);
    let _ = tpt_relay_dnp3::app::AppFragment::parse(&mut data.clone()[..]);

    // Modbus — request and response parse on a slice.
    let mut owned2 = data.clone();
    let _ = tpt_relay_modbus::frame::ModbusRequest::parse(&mut owned2);
    let _ = tpt_relay_modbus::frame::ModbusResponse::parse(&mut owned2);
});
