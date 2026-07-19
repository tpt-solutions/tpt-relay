// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Deterministic, monotonic timestamps for telemetry and event ordering.
//!
//! Grid automation needs nanosecond-resolution ordering without depending on a
//! wall clock during simulation. [`Timestamp`] therefore separates a simulated
//! time base (`sim_time_ns`) from real acquisition time.

use serde::{Deserialize, Serialize};

/// A time value in nanoseconds since an arbitrary epoch.
///
/// `sim_time_ns` is the authoritative ordering key used by control and
/// protection loops; `seq` breaks ties deterministically when two samples
/// share the same nanosecond tick (e.g. a batched GOOSE set).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Timestamp {
    /// Nanoseconds since the simulation epoch.
    pub sim_time_ns: u64,
    /// Monotonic sequence counter for tie-breaking within a tick.
    pub seq: u16,
}

impl Timestamp {
    /// Create a timestamp at `sim_time_ns` with sequence zero.
    pub fn new(sim_time_ns: u64) -> Self {
        Self {
            sim_time_ns,
            seq: 0,
        }
    }

    /// Return a copy with an incremented sequence counter.
    pub fn next_seq(&self) -> Self {
        Self {
            sim_time_ns: self.sim_time_ns,
            seq: self.seq.wrapping_add(1),
        }
    }
}

impl Default for Timestamp {
    fn default() -> Self {
        Self::new(0)
    }
}
