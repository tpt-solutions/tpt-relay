// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! DNP3 link + application layer encode/decode tests.

use tpt_relay_common::transport::{Decode, Encode};
use tpt_relay_dnp3::{
    link::{dnp3_crc, LinkFrame, LinkFunction},
    object::{AnalogInput, BinaryInput, ObjectHeader, ObjectValue},
    AppFragment, AppFunction,
};

#[test]
fn crc_is_deterministic_and_reflexive() {
    let bytes = [0x05, 0x64, 0x14, 0xC4, 0x0A, 0x00];
    let c = dnp3_crc(&bytes);
    assert_eq!(dnp3_crc(&bytes), c);
    assert_ne!(c, 0);
}

#[test]
fn link_frame_roundtrip_preserves_payload() {
    let payload = vec![0x01, 0x02, 0x03, 0x04];
    let frame = LinkFrame::unconfirmed(0x1234, 0x5678, payload.clone());
    let mut buf = [0u8; LinkFrame::MAX_LEN];
    let n = frame.encode(&mut buf).unwrap();
    let mut read = tpt_relay_common::transport::ByteBuf::new(&mut buf[..n]);
    let decoded = LinkFrame::decode(&mut read).unwrap();
    assert_eq!(decoded.function, LinkFunction::UnconfirmedUser);
    assert_eq!(decoded.source, 0x1234);
    assert_eq!(decoded.destination, 0x5678);
    assert_eq!(decoded.payload, payload);
}

#[test]
fn app_fragment_roundtrip() {
    let frag = AppFragment {
        function: AppFunction::Response,
        sequence: 3,
        objects: vec![
            (
                ObjectHeader::new(1, 1, 0),
                ObjectValue::BinaryInput(BinaryInput {
                    value: true,
                    flags: 0x81,
                }),
            ),
            (
                ObjectHeader::new(30, 2, 4),
                ObjectValue::AnalogInput(AnalogInput {
                    value: -123.0,
                    flags: 0x00,
                }),
            ),
        ],
    };
    let mut buf = [0u8; 64];
    let n = frag.encode_into(&mut buf).unwrap();
    let decoded = AppFragment::parse(&mut buf[..n]).unwrap();
    assert_eq!(decoded.function, AppFunction::Response);
    assert_eq!(decoded.objects.len(), 2);
    assert_eq!(decoded.objects[0].1, frag.objects[0].1);
    assert_eq!(decoded.objects[1].1, frag.objects[1].1);
}
