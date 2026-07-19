// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! DNP3 application-layer object model.
//!
//! Models the object headers and point values used for utility comms: binary
//! inputs (group 1), analog inputs (group 30), binary outputs / controls
//! (group 12), and their event/counter variants. This is intentionally a
//! focused subset covering relay telemetry and trip/close control.

use tpt_relay_common::error::{Error, Result};

/// A typed object value as carried by an application fragment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObjectValue {
    /// Group 1: binary input (on/off) with flags.
    BinaryInput(BinaryInput),
    /// Group 30: analog input (scaled) with flags.
    AnalogInput(AnalogInput),
    /// Group 12: binary output control (trip/close).
    BinaryOutput(bool),
}

/// Group 1 variation 1/2 binary input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BinaryInput {
    pub value: bool,
    /// Quality flags bitfield (online, chattering, etc.).
    pub flags: u8,
}

/// Group 30 variation 1/2 analog input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnalogInput {
    pub value: f64,
    pub flags: u8,
}

/// Object header identifying group/variation and the index range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectHeader {
    pub group: u8,
    pub variation: u8,
    /// Starting point index.
    pub start: u16,
    /// Number of points (1 for single-point).
    pub count: u16,
}

impl ObjectHeader {
    pub fn new(group: u8, variation: u8, start: u16) -> Self {
        Self {
            group,
            variation,
            start,
            count: 1,
        }
    }

    /// Validate the group/variation is one we implement.
    pub fn validate(&self) -> Result<()> {
        match (self.group, self.variation) {
            (1, 1..=2) | (30, 1..=6) | (12, 1) => Ok(()),
            (g, v) => Err(Error::InvalidValue {
                field: "object group/variation",
                value: u64::from(g) * 100 + u64::from(v),
            }),
        }
    }
}
