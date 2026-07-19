// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Property-based tests for the DNP3 parsers (link + application layers).
//!
//! Proves round-trip stability and, critically, that decoding arbitrary bytes
//! never panics — only returns `Ok` or a typed `Error`. The CRC-validated link
//! frame is also checked for a tamper-detection property.

use proptest::prelude::*;
use tpt_relay_common::transport::{ByteBuf, Decode, Encode};
use tpt_relay_dnp3::{
    app::{AppFragment, AppFunction},
    link::{dnp3_crc, LinkFrame, LinkFunction},
    object::{AnalogInput, BinaryInput, ObjectHeader, ObjectValue},
};

fn payload() -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(any::<u8>(), 0..200)
}

fn link_frame() -> impl Strategy<Value = LinkFrame> {
    (any::<u16>(), any::<u16>(), payload()).prop_map(|(src, dst, p)| {
        let mut f = LinkFrame::unconfirmed(src, dst, p);
        f.function = LinkFunction::UnconfirmedUser;
        f
    })
}

proptest! {
    #[test]
    fn link_roundtrip(frame in link_frame()) {
        let mut buf = [0u8; LinkFrame::MAX_LEN];
        let n = frame.encode(&mut buf).unwrap();
        let mut read = ByteBuf::new(&mut buf[..n]);
        let decoded = LinkFrame::decode(&mut read).unwrap();
        prop_assert_eq!(frame, decoded);
    }

    #[test]
    fn link_no_panic_on_garbage(bytes in proptest::collection::vec(any::<u8>(), 0..LinkFrame::MAX_LEN)) {
        let mut scratch = bytes.clone();
        let mut buf = ByteBuf::new(&mut scratch);
        let _ = LinkFrame::decode(&mut buf);
    }

    /// Flipping a single payload byte must change the CRC (no silent corruption).
    #[test]
    fn crc_detects_tamper(p in payload()) {
        prop_assume!(!p.is_empty());
        let original = dnp3_crc(&p);
        let mut flipped = p.clone();
        flipped[0] ^= 0xFF;
        prop_assert_ne!(dnp3_crc(&flipped), original);
    }
}

fn app_fragment() -> impl Strategy<Value = AppFragment> {
    (0u8..255, 0usize..16).prop_flat_map(|(seq, count)| {
        proptest::collection::vec(app_object(), 0..=count).prop_map(move |objects| AppFragment {
            function: AppFunction::Response,
            sequence: seq,
            objects,
        })
    })
}

/// An object whose header group/variation is consistent with its value type,
/// so the encode/decode pair stays aligned (group 1/2 -> binary, group 30 -> analog).
fn app_object() -> impl Strategy<Value = (ObjectHeader, ObjectValue)> {
    prop_oneof![
        any::<bool>().prop_map(|b| {
            (
                ObjectHeader::new(1, 1, 0),
                ObjectValue::BinaryInput(BinaryInput {
                    value: b,
                    flags: 0x81,
                }),
            )
        }),
        any::<i16>().prop_map(|v| {
            (
                ObjectHeader::new(30, 1, 0),
                ObjectValue::AnalogInput(AnalogInput {
                    value: f64::from(v),
                    flags: 0x00,
                }),
            )
        }),
    ]
}

proptest! {
    #[test]
    fn app_roundtrip(frag in app_fragment()) {
        let mut buf = [0u8; 512];
        let n = frag.encode_into(&mut buf).unwrap();
        let decoded = AppFragment::parse(&mut buf[..n]).unwrap();
        // Re-encoding the decoded fragment must be byte-identical (canonical form),
        // which proves the encode/decode pair is lossless for its own representation.
        let mut buf2 = [0u8; 512];
        let n2 = decoded.encode_into(&mut buf2).unwrap();
        prop_assert_eq!(n, n2);
        prop_assert_eq!(&buf[..n], &buf2[..n2]);
    }

    #[test]
    fn app_no_panic_on_garbage(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let mut scratch = bytes.clone();
        let _ = AppFragment::parse(&mut scratch);
    }
}
