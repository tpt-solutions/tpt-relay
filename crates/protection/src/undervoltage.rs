// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Undervoltage protection element (27 function).
//!
//! Trips (or raises an alarm) when the measured bus voltage drops below the
//! pickup threshold for the configured delay — a classic indicator of a
//! downstream fault or loss of supply.

use crate::{Decision, Trip};

/// Settings for an undervoltage element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UndervoltageSettings {
    /// Pickup voltage in volts; trip when `v <= pickup_volts`.
    pub pickup_volts: f64,
    /// Reset voltage; element drops out when `v >= reset_volts`.
    pub reset_volts: f64,
    /// Time delay in seconds before tripping.
    pub delay_s: f64,
}

impl Default for UndervoltageSettings {
    fn default() -> Self {
        Self {
            pickup_volts: 0.88 * 120.0,
            reset_volts: 0.95 * 120.0,
            delay_s: 0.5,
        }
    }
}

/// Stateful undervoltage element.
#[derive(Debug, Clone, Copy)]
pub struct UndervoltageElement {
    settings: UndervoltageSettings,
    elapsed_s: f64,
    latched: bool,
}

impl UndervoltageElement {
    pub fn new(settings: UndervoltageSettings) -> Self {
        Self {
            settings,
            elapsed_s: 0.0,
            latched: false,
        }
    }

    /// Evaluate one sample.
    pub fn evaluate(&mut self, voltage: f64, dt_s: f64) -> Trip {
        let under = voltage <= self.settings.pickup_volts;
        let above_reset = voltage >= self.settings.reset_volts;

        if above_reset {
            self.elapsed_s = 0.0;
            self.latched = false;
            return Trip::blocked("undervoltage");
        }

        if under {
            self.elapsed_s += dt_s;
        }
        if self.elapsed_s >= self.settings.delay_s {
            self.latched = true;
        }

        if self.latched {
            Trip::tripped("undervoltage")
        } else {
            Trip::blocked("undervoltage")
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
