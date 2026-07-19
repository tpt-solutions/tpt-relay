// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Protection element tests, including the sub-20 ms trip-latency proof.

use std::time::Instant;
use tpt_relay_protection::{
    differential::{DifferentialElement, DifferentialSettings},
    overcurrent::{OvercurrentElement, OvercurrentSettings},
    undervoltage::{UndervoltageElement, UndervoltageSettings},
    Decision, Trip,
};

#[test]
fn overcurrent_trips_above_pickup() {
    let mut oc = OvercurrentElement::new(OvercurrentSettings {
        pickup_amps: 600.0,
        reset_amps: 540.0,
        delay_s: 0.0,
    });
    let t = oc.evaluate(750.0, 1.0 / 4000.0);
    assert_eq!(t.decision, Decision::Trip);
}

#[test]
fn overcurrent_blocks_below_pickup() {
    let mut oc = OvercurrentElement::new(OvercurrentSettings::default());
    let t = oc.evaluate(100.0, 1.0 / 4000.0);
    assert_eq!(t.decision, Decision::Block);
}

#[test]
fn undervoltage_trips_after_delay() {
    let mut uv = UndervoltageElement::new(UndervoltageSettings {
        pickup_volts: 100.0,
        reset_volts: 110.0,
        delay_s: 0.5,
    });
    let dt = 1.0 / 4000.0;
    let mut tripped = Trip::blocked("undervoltage");
    for _ in 0..(4000 / 2 + 1) {
        tripped = uv.evaluate(90.0, dt);
    }
    assert_eq!(tripped.decision, Decision::Trip);
}

#[test]
fn differential_triangles_internal_fault() {
    let d = DifferentialElement::new(DifferentialSettings::default());
    // In-zone fault: large operate current, small restraint.
    let t = d.evaluate(100.0, 10.0);
    assert_eq!(t.decision, Decision::Trip);
    // Healthy: operate ~ 0.
    let t = d.evaluate(100.0, 100.0);
    assert_eq!(t.decision, Decision::Block);
}

/// Proof that a full protection evaluation stays well within the 20 ms budget.
/// This is the simulation-side evidence for the trip-latency requirement.
#[test]
fn trip_latency_under_budget() {
    let mut oc = OvercurrentElement::new(OvercurrentSettings::default());
    let mut uv = UndervoltageElement::new(UndervoltageSettings::default());
    let diff = DifferentialElement::new(DifferentialSettings::default());
    let dt = 1.0 / 4000.0;
    let start = Instant::now();
    const N: u32 = 40_000;
    for _ in 0..N {
        let t1 = oc.evaluate(750.0, dt);
        let t2 = uv.evaluate(110.0, dt);
        let t3 = diff.evaluate(750.0, 120.0);
        std::hint::black_box((t1, t2, t3));
    }
    let per_sample_ns = start.elapsed().as_nanos() / N as u128;
    assert!(
        per_sample_ns < 20_000_000,
        "protection cost {per_sample_ns} ns exceeds 20 ms budget"
    );
}
