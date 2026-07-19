// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Phase 3 integration: full protocol + control + protection stack against the
//! bench rig using non-live dummy breakers.
//!
//! This is the end-to-end HIL exercise. It does NOT touch real equipment: the
//! `SimHardware` backend models breakers as coils/contacts and current/voltage
//! are injected as numeric samples. A passing run is the Phase 3 gate before
//! any live deployment (which remains an explicit Phase 4 safety-review gate).

use tpt_relay_sim::hardware::RelayInterface;
use tpt_relay_sim::{BenchRig, TRIP_BUDGET};

#[test]
fn full_stack_trips_fault_and_isolates() {
    let mut rig = BenchRig::new();
    let report = rig.run(500, 50, 1800.0); // 1800 A fault >> 600 A pickup

    assert_eq!(report.tripped_breaker.as_deref(), Some("BRK-FEEDER"));
    // Dummy breaker is now open (isolated the faulted feeder).
    assert!(!rig.hw.read_status("BRK-FEEDER").unwrap());
    // Latency evidence: worst-case protection+command under budget.
    assert!(
        report.within_budget,
        "worst trip latency {:?} exceeded budget {:?}",
        report.worst_trip_latency, TRIP_BUDGET
    );
    assert!(report.samples >= 500);
}

#[test]
fn full_stack_stable_under_normal_load() {
    let mut rig = BenchRig::new();
    let report = rig.run(500, 50, 320.0); // normal load, below pickup
    assert!(report.tripped_breaker.is_none());
    assert!(rig.hw.read_status("BRK-FEEDER").unwrap()); // still closed
}
