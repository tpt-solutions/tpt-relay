// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Round-trip tests for the IEC 61850 GOOSE model.

use tpt_relay_common::transport::{Decode, Encode};
use tpt_relay_iec61850::{GooseEntry, GooseMessage, GooseState, GooseValue};

fn sample() -> GooseMessage {
    GooseMessage {
        go_cb_ref: "IED1/LLN0$GO$gcb1".into(),
        t_allowed_late_ms: 10,
        datset: "IED1/LLN0$DS$trip".into(),
        go_id: "trip".into(),
        st_num: 3,
        sq_num: 1,
        test: false,
        conf_rev: 1,
        nds_com: true,
        num_entries: 2,
        entries: vec![
            GooseEntry {
                name: "Pos".into(),
                value: GooseValue::Bool(true),
            },
            GooseEntry {
                name: "Amp".into(),
                value: GooseValue::Float32(741.5),
            },
        ],
    }
}

#[test]
fn goose_encode_decode_roundtrip() {
    let msg = sample();
    let mut buf = [0u8; GooseMessage::MAX_LEN];
    let n = msg.encode(&mut buf).unwrap();
    let mut read = tpt_relay_common::transport::ByteBuf::new(&mut buf[..n]);
    let decoded = GooseMessage::decode(&mut read).unwrap();
    assert_eq!(msg, decoded);
}

#[test]
fn goose_detects_new_state() {
    let msg = sample();
    let mut state = GooseState::default();
    assert!(msg.is_new_state(&state));
    state.st_num = msg.st_num;
    state.sq_num = msg.sq_num;
    assert!(!msg.is_new_state(&state));
}

#[test]
fn goose_rejects_zero_seq() {
    let mut msg = sample();
    msg.st_num = 0;
    msg.sq_num = 0;
    assert!(msg.validate().is_err());
}

#[test]
fn goose_rejects_mismatched_entry_count() {
    let mut msg = sample();
    msg.num_entries = 5;
    assert!(msg.validate().is_err());
}
