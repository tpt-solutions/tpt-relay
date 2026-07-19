// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Differential protection element (87 function).
//!
//! Compares currents entering and leaving a protected zone (e.g. a transformer
//! or bus). Under healthy operation the sum is ~zero; a fault inside the zone
//! produces a differential current. A slope/restraint characteristic prevents
//! false trips from CT saturation and ratio mismatches.

use crate::{Decision, Trip};

/// Settings for a differential element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DifferentialSettings {
    /// Minimum differential current to consider (bias floor), in amps.
    pub min_diff_amps: f64,
    /// Slope of the restraint characteristic (per unit of restraint current).
    pub slope: f64,
}

impl Default for DifferentialSettings {
    fn default() -> Self {
        Self {
            min_diff_amps: 0.2,
            slope: 0.25,
        }
    }
}

/// Stateless differential element. One shot per sample.
#[derive(Debug, Clone, Copy)]
pub struct DifferentialElement {
    settings: DifferentialSettings,
}

impl DifferentialElement {
    pub fn new(settings: DifferentialSettings) -> Self {
        Self { settings }
    }

    /// Evaluate from the currents on each side of the zone.
    ///
    /// * `i_in` — current into the zone.
    /// * `i_out` — current out of the zone.
    ///
    /// Operate current = |`i_in` − `i_out`|; restraint = (`i_in` + `i_out`)/2.
    /// Trips when operate > max(min_diff, slope × restraint).
    pub fn evaluate(&self, i_in: f64, i_out: f64) -> Trip {
        let operate = (i_in - i_out).abs();
        let restraint = (i_in + i_out).abs() / 2.0;
        let threshold = self
            .settings
            .min_diff_amps
            .max(self.settings.slope * restraint);
        if operate > threshold {
            Trip::tripped("differential")
        } else {
            Trip::blocked("differential")
        }
    }

    pub fn decision(&self, operate: f64, restraint: f64) -> Decision {
        let threshold = self
            .settings
            .min_diff_amps
            .max(self.settings.slope * restraint);
        if operate > threshold {
            Decision::Trip
        } else {
            Decision::Block
        }
    }
}
