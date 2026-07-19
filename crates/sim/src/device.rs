// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Mock IED / RTU endpoint for protocol and protection testing.
//!
//! A `MockIed` holds a small bank of analog/binary points and a set of breaker
//! states. Protocol crates can read its points and issue control actions; the
//! protection engine can drive its breakers. This makes the whole stack
//! exercisable end-to-end in simulation. Breakers are **simulated** — no real
//! equipment is ever actuated by this crate.

use std::collections::BTreeMap;
use tpt_relay_common::measurement::{Measurement, Value};

/// State of a simulated breaker / switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakerState {
    Open,
    Closed,
}

impl BreakerState {
    pub fn is_closed(&self) -> bool {
        *self == BreakerState::Closed
    }
}

/// A simulated Intelligent Electronic Device endpoint.
#[derive(Debug, Clone)]
pub struct MockIed {
    pub name: String,
    analogs: BTreeMap<String, f64>,
    binaries: BTreeMap<String, bool>,
    breakers: BTreeMap<String, BreakerState>,
}

impl MockIed {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            analogs: BTreeMap::new(),
            binaries: BTreeMap::new(),
            breakers: BTreeMap::new(),
        }
    }

    pub fn set_analog(&mut self, name: &str, v: f64) {
        self.analogs.insert(name.to_string(), v);
    }

    pub fn set_binary(&mut self, name: &str, v: bool) {
        self.binaries.insert(name.to_string(), v);
    }

    pub fn set_breaker(&mut self, name: &str, s: BreakerState) {
        self.breakers.insert(name.to_string(), s);
    }

    /// Raw analog value (0.0 if absent).
    pub fn analog(&self, name: &str) -> f64 {
        *self.analogs.get(name).unwrap_or(&0.0)
    }

    /// Read an analog point as a measurement.
    pub fn read_analog(&self, name: &str) -> Measurement {
        Measurement::new(Value::Analog(*self.analogs.get(name).unwrap_or(&0.0)))
    }

    pub fn read_binary(&self, name: &str) -> Measurement {
        Measurement::new(Value::Binary(*self.binaries.get(name).unwrap_or(&false)))
    }

    pub fn breaker(&self, name: &str) -> BreakerState {
        *self.breakers.get(name).unwrap_or(&BreakerState::Open)
    }

    /// Trip a breaker (open). Returns the new state.
    pub fn trip(&mut self, name: &str) -> BreakerState {
        self.breakers.insert(name.to_string(), BreakerState::Open);
        BreakerState::Open
    }

    /// Close a breaker. Returns the new state.
    pub fn close(&mut self, name: &str) -> BreakerState {
        self.breakers.insert(name.to_string(), BreakerState::Closed);
        BreakerState::Closed
    }

    /// Snapshot of all analog names (for discovery).
    pub fn analog_names(&self) -> Vec<String> {
        self.analogs.keys().cloned().collect()
    }
}
