// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! LFC / AGC control loop tests.

use tpt_relay_control::{Agc, AgcSettings, AgcUnit, Lfc, LfcSettings};

#[test]
fn lfc_drives_frequency_to_nominal() {
    // Plant: frequency deviation (Hz) = -gain * generation_imbalance, where
    // imbalance = load - (base_gen + delta_p). The PI controller raises delta_p
    // until the imbalance (and thus the deviation) goes to zero.
    let mut lfc = Lfc::new(LfcSettings::default());
    let dt = 1.0 / 50.0;
    let load_mw = 100.0;
    let base_gen = 95.0;
    let gain = 0.06;
    let mut hz = 60.0 - gain * (load_mw - base_gen);
    for _ in 0..50000 {
        let step = lfc.step(hz, dt);
        let delta_p = step;
        let imbalance = load_mw - (base_gen + delta_p);
        hz = 60.0 - gain * imbalance;
    }
    assert!((hz - 60.0).abs() < 0.01, "hz settled at {hz}");
}

#[test]
fn lfc_positive_when_slow() {
    let mut lfc = Lfc::new(LfcSettings::default());
    let dp = lfc.step(59.5, 1.0 / 50.0);
    assert!(dp > 0.0, "slow frequency should request more generation");
}

#[test]
fn agc_respects_headroom() {
    let units = [
        AgcUnit {
            id: 0,
            participation: 0.6,
            min_mw: 0.0,
            max_mw: 10.0,
            current_mw: 9.5,
        },
        AgcUnit {
            id: 1,
            participation: 0.4,
            min_mw: 0.0,
            max_mw: 50.0,
            current_mw: 5.0,
        },
    ];
    let agc = Agc::new(AgcSettings::default());
    let targets = agc.allocate(&units, 20.0);
    // Unit 0 caps at its max; overflow goes to unit 1.
    assert!((targets[0] - 10.0).abs() < 1e-6);
    assert!(targets[1] > units[1].current_mw);
}

#[test]
fn agc_preserves_total_change() {
    let units = [
        AgcUnit {
            id: 0,
            participation: 0.5,
            min_mw: 0.0,
            max_mw: 100.0,
            current_mw: 10.0,
        },
        AgcUnit {
            id: 1,
            participation: 0.5,
            min_mw: 0.0,
            max_mw: 100.0,
            current_mw: 10.0,
        },
    ];
    let agc = Agc::new(AgcSettings {
        ramp_limit_mw: 100.0,
    });
    let targets = agc.allocate(&units, 20.0);
    let total_delta: f64 = units
        .iter()
        .zip(&targets)
        .map(|(u, t)| t - u.current_mw)
        .sum();
    assert!((total_delta - 20.0).abs() < 1e-6);
}
