// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Load Frequency Control (LFC) loop.
//!
//! A discrete PI controller that drives the area frequency `f` toward the
//! nominal `f0` (50 or 60 Hz) by adjusting the generation setpoint `ΔP`. The
//! loop is pure and allocation-free so it can run inside a fixed-rate timer
//! interrupt on the target RTOS.

use tpt_relay_common::time::Timestamp;

/// LFC tuning gains and nominal point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LfcSettings {
    /// Nominal frequency (Hz), e.g. 60.0 or 50.0.
    pub nominal_hz: f64,
    /// Proportional gain (MW/Hz).
    pub kp: f64,
    /// Integral gain (MW/(Hz·s)).
    pub ki: f64,
    /// Clamp on the total output (MW).
    pub output_limit_mw: f64,
}

impl Default for LfcSettings {
    fn default() -> Self {
        Self {
            nominal_hz: 60.0,
            kp: 1.5,
            ki: 0.4,
            output_limit_mw: 50.0,
        }
    }
}

/// Stateful LFC controller.
#[derive(Debug, Clone, Copy)]
pub struct Lfc {
    settings: LfcSettings,
    integral: f64,
}

impl Lfc {
    pub fn new(settings: LfcSettings) -> Self {
        Self {
            settings,
            integral: 0.0,
        }
    }

    /// One control step. Returns the required generation adjustment `ΔP` (MW).
    pub fn step(&mut self, measured_hz: f64, dt_s: f64) -> f64 {
        let error = self.settings.nominal_hz - measured_hz; // +ve when slow
        self.integral += self.settings.ki * error * dt_s;
        let limit = self.settings.output_limit_mw;
        self.integral = self.integral.clamp(-limit, limit);
        (self.settings.kp * error + self.integral).clamp(-limit, limit)
    }

    /// Reset the integrator (used on mode change / large disturbance).
    pub fn reset(&mut self) {
        self.integral = 0.0;
    }
}

/// Bundles a frequency sample with the controller response for logging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LfcSample {
    pub at: Timestamp,
    pub measured_hz: f64,
    pub delta_p_mw: f64,
}
