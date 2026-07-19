// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Overcurrent protection element (51 / 50 functions).
//!
//! Trips when the measured phase current exceeds the pickup setting. A reset
//! margin provides dropout hysteresis to avoid breaker chatter.

use crate::{Decision, Trip};

/// Settings for an overcurrent element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OvercurrentSettings {
    /// Pickup current in amperes (RMS). Trip when `i >= pickup`.
    pub pickup_amps: f64,
    /// Reset current; element drops out when `i <= reset_amps`.
    pub reset_amps: f64,
    /// Optional time-delay dial in seconds (0 = instantaneous / 50 function).
    pub delay_s: f64,
}

impl Default for OvercurrentSettings {
    fn default() -> Self {
        Self {
            pickup_amps: 600.0,
            reset_amps: 540.0,
            delay_s: 0.0,
        }
    }
}

/// Stateful overcurrent element with integrate-and-trip timing.
#[derive(Debug, Clone, Copy)]
pub struct OvercurrentElement {
    settings: OvercurrentSettings,
    elapsed_s: f64,
    latched: bool,
}

impl OvercurrentElement {
    pub fn new(settings: OvercurrentSettings) -> Self {
        Self {
            settings,
            elapsed_s: 0.0,
            latched: false,
        }
    }

    /// Evaluate one sample. `dt_s` is the sampling period (must be > 0).
    pub fn evaluate(&mut self, current_amps: f64, dt_s: f64) -> Trip {
        let over = current_amps >= self.settings.pickup_amps;
        let below_reset = current_amps <= self.settings.reset_amps;

        if below_reset {
            self.elapsed_s = 0.0;
            self.latched = false;
            return Trip::blocked("overcurrent");
        }

        if over {
            self.elapsed_s += dt_s;
        }
        if self.settings.delay_s == 0.0 {
            if over {
                self.latched = true;
            }
        } else if self.elapsed_s >= self.settings.delay_s {
            self.latched = true;
        }

        if self.latched {
            Trip::tripped("overcurrent")
        } else {
            Trip::blocked("overcurrent")
        }
    }

    pub fn decision(&self) -> Decision {
        if self.latched {
            Decision::Trip
        } else {
            Decision::Block
        }
    }
}
