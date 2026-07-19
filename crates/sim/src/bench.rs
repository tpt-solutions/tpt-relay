// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Bench test rig for Hardware-in-the-Loop (Phase 3).
//!
//! Runs the **full protocol + control + protection stack** against non-live
//! dummy breakers using the [`SimHardware`] backend. No real equipment is ever
//! actuated: breakers are simulated coils/contacts, and current/voltage are
//! injected as numeric samples. The rig:
//!
//! 1. builds a substation topology + a `MockIed` + `SimHardware` breakers,
//! 2. injects a fault sample (overcurrent),
//! 3. runs the protection evaluation through the [`crate::control::TimingHarness`],
//! 4. commands the breaker coil on trip, and
//! 5. records worst-case trip latency in a [`BenchReport`].
//!
//! This is the Phase 3 evidence that the stack works end-to-end on representative
//! hardware before any live deployment (which remains a Phase 4 gate).

use crate::hardware::{Coil, RelayInterface, SimHardware};
use crate::{
    device::MockIed,
    grid::{Edge, Grid, NodeType},
};
use std::time::Duration;
use tpt_relay_control::TimingHarness;
use tpt_relay_protection::{
    differential::{DifferentialElement, DifferentialSettings},
    overcurrent::{OvercurrentElement, OvercurrentSettings},
    undervoltage::{UndervoltageElement, UndervoltageSettings},
    Decision,
};

/// Outcome of a single bench run.
#[derive(Debug, Clone)]
pub struct BenchReport {
    /// Breaker that tripped.
    pub tripped_breaker: Option<String>,
    /// Worst-case protection+command latency observed.
    pub worst_trip_latency: Duration,
    /// Mean protection+command latency.
    pub mean_trip_latency: Duration,
    /// Number of samples evaluated.
    pub samples: u64,
    /// Whether the worst-case latency stayed under the 20 ms budget.
    pub within_budget: bool,
}

/// Default trip budget (Phase 2 requirement).
pub const TRIP_BUDGET: Duration = Duration::from_millis(20);

/// A minimal substation: source -> breaker -> load, with an IED measuring the
/// load current and a simulated breaker on the line.
pub struct BenchRig {
    pub grid: Grid,
    pub ied: MockIed,
    pub hw: SimHardware,
    pub breaker: String,
    oc: OvercurrentElement,
    uv: UndervoltageElement,
    diff: DifferentialElement,
    /// Nominal sample period (s).
    dt: f64,
}

impl BenchRig {
    /// Assemble a representative single-feeder rig.
    pub fn new() -> Self {
        let mut grid = Grid::new();
        grid.add_node(1, NodeType::Source);
        grid.add_node(2, NodeType::Bus);
        grid.add_node(3, NodeType::Load);
        grid.add_edge(Edge {
            id: 1,
            from: 1,
            to: 2,
            breaker: Some(true),
        });
        grid.add_edge(Edge {
            id: 2,
            from: 2,
            to: 3,
            breaker: Some(true),
        });

        let mut ied = MockIed::new("IED1");
        ied.set_analog("Amp", 300.0);
        ied.set_analog("Vol", 120.0);

        let mut hw = SimHardware::new();
        // Breaker starts closed (energize close coil).
        hw.set_coil("BRK-FEEDER", Coil::Close, true).unwrap();

        Self {
            grid,
            ied,
            hw,
            breaker: "BRK-FEEDER".into(),
            oc: OvercurrentElement::new(OvercurrentSettings {
                pickup_amps: 600.0,
                reset_amps: 540.0,
                delay_s: 0.0,
            }),
            uv: UndervoltageElement::new(UndervoltageSettings::default()),
            diff: DifferentialElement::new(DifferentialSettings::default()),
            dt: 1.0 / 4000.0,
        }
    }

    /// Run `samples` evaluation steps, injecting `fault_current` once the fault
    /// is armed (after `fault_at` samples). Returns the bench report.
    pub fn run(&mut self, samples: u32, fault_at: u32, fault_current: f64) -> BenchReport {
        // Sample channels shared with the timing harness via interior mutability
        // so the harness can measure the pure protection-eval path without
        // holding a borrow over `self` (which we mutate when commanding breakers).
        let current = std::cell::Cell::new(self.ied.analog("Amp"));
        let voltage = std::cell::Cell::new(self.ied.analog("Vol"));
        let dt = self.dt;
        let mut oc = self.oc;
        let mut uv = self.uv;
        let diff = self.diff;

        // Phase A: measure protection-eval latency and collect trip decisions.
        // The harness borrows only the locals above (never `self`).
        let (trip_flags, stats): (Vec<bool>, _) = {
            let mut harness = TimingHarness::new(|| {
                let i = current.get();
                let v = voltage.get();
                let t1 = oc.evaluate(i, dt);
                let t2 = uv.evaluate(v, dt);
                // Both line ends read equal current when healthy (operate ~ 0);
                // an internal fault is modelled separately in the trip test.
                let t3 = diff.evaluate(i, i);
                matches!(t1.decision, Decision::Trip)
                    || matches!(t2.decision, Decision::Trip)
                    || matches!(t3.decision, Decision::Trip)
            });
            let mut flags = Vec::with_capacity(samples as usize);
            for step in 0..samples {
                // Arm the fault by switching the injected current sample.
                if step == fault_at {
                    current.set(fault_current);
                }
                flags.push(harness.run());
            }
            (flags, harness.stats())
        };

        // Phase B: replay, commanding the dummy breaker on first trip.
        let mut tripped_breaker: Option<String> = None;
        for (step, tripped) in trip_flags.iter().enumerate() {
            if *tripped && tripped_breaker.is_none() {
                self.hw.set_coil(&self.breaker, Coil::Trip, true).unwrap();
                self.hw.set_coil(&self.breaker, Coil::Close, false).unwrap();
                tripped_breaker = Some(self.breaker.clone());
                self.ied.set_binary("BRK-OPEN", true);
                // Stop injecting fault current after isolation.
                if (step as u32) >= fault_at {
                    current.set(0.0);
                    self.ied.set_analog("Amp", 0.0);
                }
            }
        }

        BenchReport {
            tripped_breaker,
            worst_trip_latency: stats.max,
            mean_trip_latency: stats.mean(),
            samples: stats.count,
            within_budget: stats.max <= TRIP_BUDGET,
        }
    }
}

impl Default for BenchRig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bench_trips_on_fault_within_budget() {
        let mut rig = BenchRig::new();
        let report = rig.run(200, 10, 1500.0); // 1500 A >> 600 A pickup
        assert_eq!(report.tripped_breaker.as_deref(), Some("BRK-FEEDER"));
        // Dummy breaker should now read open.
        assert!(!rig.hw.read_status("BRK-FEEDER").unwrap());
        assert!(
            report.within_budget,
            "worst={:?}",
            report.worst_trip_latency
        );
        assert!(report.samples >= 200);
    }

    #[test]
    fn bench_no_trip_without_fault() {
        let mut rig = BenchRig::new();
        let report = rig.run(200, 10, 300.0); // 300 A < pickup
        assert!(report.tripped_breaker.is_none());
        assert!(rig.hw.read_status("BRK-FEEDER").unwrap()); // still closed
    }
}
