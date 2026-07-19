// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Deterministic fixed-step simulation driver.
//!
//! Drives a system under test forward in equal time steps so control/protection
//! behavior is reproducible. Time advances only by `dt`, never by wall clock,
//! making tests deterministic across machines.

use tpt_relay_common::time::Timestamp;

/// A deterministic simulation clock + step counter.
#[derive(Debug, Clone, Copy)]
pub struct SimHarness {
    dt_s: f64,
    step: u64,
    sim_time_ns: u64,
}

impl SimHarness {
    /// Create a harness stepping `dt_s` seconds per tick.
    pub fn new(dt_s: f64) -> Self {
        assert!(dt_s > 0.0, "dt must be positive");
        Self {
            dt_s,
            step: 0,
            sim_time_ns: 0,
        }
    }

    /// Current simulation time in seconds.
    pub fn sim_time_s(&self) -> f64 {
        self.sim_time_ns as f64 / 1e9
    }

    /// Current step index.
    pub fn step(&self) -> u64 {
        self.step
    }

    /// Current timestamp (used to tag measurements/events).
    pub fn timestamp(&self) -> Timestamp {
        Timestamp::new(self.sim_time_ns)
    }

    /// Advance one step, returning the new timestamp.
    pub fn tick(&mut self) -> Timestamp {
        self.step += 1;
        self.sim_time_ns += (self.dt_s * 1e9) as u64;
        self.timestamp()
    }

    /// Step size in seconds.
    pub fn dt_s(&self) -> f64 {
        self.dt_s
    }
}
