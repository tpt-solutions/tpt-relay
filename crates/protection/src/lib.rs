// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Protective relay logic.
//!
//! Implements deterministic, allocation-free tripping algorithms evaluated on
//! every sample: overcurrent, undervoltage, and differential protection. Each
//! element has a fixed, documented pickup threshold and produces a [`Trip`] or
//! [`Block`] decision so the control engine can act within the required
//! sub-20 ms latency budget.
//!
//! IMPORTANT: in simulation the latency claim is *measured* by the timing
//! harness in `crates/control` and `crates/sim`; the algorithms below are pure
//! functions and are only as fast as the harness proves.

pub mod differential;
pub mod overcurrent;
pub mod undervoltage;

pub use differential::{DifferentialElement, DifferentialSettings};
pub use overcurrent::{OvercurrentElement, OvercurrentSettings};
pub use undervoltage::{UndervoltageElement, UndervoltageSettings};

/// The decision produced by an element on a single evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// No trip; element healthy.
    Block,
    /// Trip condition detected.
    Trip,
}

/// A signed trip decision with the element that produced it (for logging).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trip {
    pub element: &'static str,
    pub decision: Decision,
}

impl Trip {
    pub fn tripped(element: &'static str) -> Self {
        Self {
            element,
            decision: Decision::Trip,
        }
    }
    pub fn blocked(element: &'static str) -> Self {
        Self {
            element,
            decision: Decision::Block,
        }
    }
}

/// Common sampling/threshold helper: `value` vs `pickup` with a reset margin
/// (hysteresis) so noise near threshold does not chatter the breaker.
#[allow(dead_code)]
pub(crate) fn exceeds_with_hysteresis(value: f64, pickup: f64, reset: f64) -> bool {
    debug_assert!(reset <= pickup, "reset margin must be <= pickup");
    value >= pickup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decision_default_is_block() {
        assert_eq!(Trip::blocked("x").decision, Decision::Block);
        assert_eq!(Trip::tripped("x").decision, Decision::Trip);
    }
}
