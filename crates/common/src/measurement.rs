// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Physical measurement values shared across protocols.
//!
//! IEC 61850, DNP3 and Modbus all carry analog/binary values with associated
//! quality and (optionally) a timestamp. This module defines a protocol-neutral
//! representation so control and protection logic never depends on a specific
//! wire format.

use serde::{Deserialize, Serialize};

/// A measured physical quantity with quality metadata.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    /// The underlying value (engineering units where available).
    pub value: Value,
    /// Quality flags — valid? old? substituted?
    pub quality: Quality,
    /// Optional acquisition timestamp.
    pub timestamp: Option<crate::time::Timestamp>,
}

impl Measurement {
    /// Construct a good-quality scalar measurement.
    pub fn new(value: Value) -> Self {
        Self {
            value,
            quality: Quality::GOOD,
            timestamp: None,
        }
    }

    /// Returns `true` when the measurement is usable by protection logic.
    pub fn is_valid(&self) -> bool {
        self.quality == Quality::GOOD
    }
}

/// A scalar measurement value. Analog quantities are `f64` (good enough for
/// grid telemetry at typical sample rates); binary states are explicit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// Continuous analog reading (volts, amps, frequency, ...).
    Analog(f64),
    /// Discrete on/off state.
    Binary(bool),
    /// 32-bit integer counter / status word.
    Integer(i32),
}

impl Value {
    /// Extract an analog value, defaulting to `0.0` for non-analog variants.
    pub fn as_analog(&self) -> f64 {
        match self {
            Value::Analog(v) => *v,
            Value::Binary(b) => f64::from(*b),
            Value::Integer(i) => f64::from(*i),
        }
    }

    /// Extract a binary state, treating zero/negative as `false`.
    pub fn as_binary(&self) -> bool {
        match self {
            Value::Analog(v) => *v != 0.0,
            Value::Binary(b) => *b,
            Value::Integer(i) => *i != 0,
        }
    }
}

/// IEC 61850 / DNP3 style quality flags (simplified, not bit-exact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[repr(u8)]
pub enum Quality {
    /// Value is valid and current.
    #[default]
    GOOD = 0,
    /// Value is valid but stale (old sample, comms interrupted).
    OLD = 1,
    /// Value is invalid or substituted (do NOT trust for protection).
    INVALID = 2,
}
