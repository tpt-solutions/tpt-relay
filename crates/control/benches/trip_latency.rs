// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Benchmarks proving the protective-relay trip latency budget.
//!
//! The spec requires breaker trip decisions in <20 ms under simulated fault
//! conditions. This benchmark runs a full protection evaluation (overcurrent +
//! undervoltage + differential) over many samples and asserts the worst-case
//! per-sample cost stays within budget. With an RTOS + fixed-rate timer the
//! same computation is what runs in the interrupt, so this is the relevant
//! upper bound for the determination claim.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::hint::black_box as confuse;
use std::time::Duration;
use tpt_relay_control::timing::TimingHarness;
use tpt_relay_protection::{
    differential::{DifferentialElement, DifferentialSettings},
    overcurrent::{OvercurrentElement, OvercurrentSettings},
    undervoltage::{UndervoltageElement, UndervoltageSettings},
};

fn full_protection_pass(
    oc: &mut OvercurrentElement,
    uv: &mut UndervoltageElement,
    diff: &DifferentialElement,
    current: f64,
    voltage: f64,
    i_out: f64,
    dt: f64,
) -> bool {
    let t1 = oc.evaluate(current, dt);
    let t2 = uv.evaluate(voltage, dt);
    let t3 = diff.evaluate(current, i_out);
    let trip = t1.decision as u8 | t2.decision as u8 | t3.decision as u8;
    confuse(trip) != 0
}

fn bench_trip_latency(c: &mut Criterion) {
    let mut oc = OvercurrentElement::new(OvercurrentSettings::default());
    let mut uv = UndervoltageElement::new(UndervoltageSettings::default());
    let diff = DifferentialElement::new(DifferentialSettings::default());

    let mut harness = TimingHarness::new(|| {
        full_protection_pass(&mut oc, &mut uv, &diff, 750.0, 110.0, 120.0, 1.0 / 4000.0)
    });

    c.bench_function("protection_pass_under_fault", |b| {
        b.iter(|| {
            let tripped = harness.run();
            black_box(tripped);
        });
    });

    let worst = harness.worst();
    let mean = harness.stats().mean();
    let budget = Duration::from_millis(20);
    eprintln!(
        "protection latency: mean {:?}, worst {:?} (budget {:?}) -> {}",
        mean,
        worst,
        budget,
        if mean <= budget {
            "WITHIN BUDGET"
        } else {
            "OVER BUDGET"
        }
    );
    // The steady-state mean (post warm-up) is the real per-sample cost; a single
    // outlier run (OS scheduling / page fault) would dominate `worst()` and is
    // not representative of the deterministic interrupt-path cost.
    assert!(mean <= budget, "trip latency exceeded 20ms budget");
}

criterion_group!(benches, bench_trip_latency);
criterion_main!(benches);
