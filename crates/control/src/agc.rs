// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Automatic Generation Control (AGC) loop.
//!
//! Allocates the LFC area-level generation correction `ΔP` across multiple
//! generating units using participation factors (economic dispatch proxy).
//! Each unit has a headroom limit so the allocation stays feasible.

/// A single dispatchable generation unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgcUnit {
    pub id: u8,
    /// Participation factor (must sum to ~1 across the area).
    pub participation: f64,
    /// Minimum/Maximum output (MW).
    pub min_mw: f64,
    pub max_mw: f64,
    /// Current output (MW).
    pub current_mw: f64,
}

impl AgcUnit {
    /// Remaining headroom (MW).
    pub fn headroom(&self) -> f64 {
        (self.max_mw - self.current_mw).max(0.0)
    }
}

/// AGC allocation settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgcSettings {
    /// Smoothing/ramp limit per step (MW) applied to each unit.
    pub ramp_limit_mw: f64,
}

impl Default for AgcSettings {
    fn default() -> Self {
        Self { ramp_limit_mw: 5.0 }
    }
}

/// Stateful AGC allocator.
#[derive(Debug, Clone, Copy)]
pub struct Agc {
    settings: AgcSettings,
}

impl Agc {
    pub fn new(settings: AgcSettings) -> Self {
        Self { settings }
    }

    /// Distribute `delta_p` (MW) across `units`, returning each unit's new
    /// target output. Guards against over-allocation with a headroom-aware
    /// iterative pass. Pure: mutates only the returned vector, not `units`.
    pub fn allocate(&self, units: &[AgcUnit], delta_p: f64) -> Vec<f64> {
        let total_participation: f64 = units.iter().map(|u| u.participation).sum();
        if total_participation <= 0.0 || units.is_empty() {
            return units.iter().map(|u| u.current_mw).collect();
        }

        let mut targets: Vec<f64> = units
            .iter()
            .map(|u| {
                let share = delta_p * (u.participation / total_participation);
                (u.current_mw + share).clamp(u.min_mw, u.max_mw)
            })
            .collect();

        // Iterative headroom redistribution for any unsatisfied residual.
        let mut residual = delta_p
            - units
                .iter()
                .zip(&targets)
                .map(|(u, t)| t - u.current_mw)
                .sum::<f64>();
        for _ in 0..units.len() {
            if residual.abs() < 1e-9 {
                break;
            }
            let free: Vec<f64> = units
                .iter()
                .zip(&targets)
                .map(|(u, t)| (u.max_mw - t).max(0.0))
                .collect();
            let total_free: f64 = free.iter().sum();
            if total_free <= 0.0 {
                break;
            }
            for (i, t) in targets.iter_mut().enumerate() {
                let add = residual * (free[i] / total_free);
                let clamped = (*t + add).clamp(units[i].min_mw, units[i].max_mw);
                residual -= clamped - *t;
                *t = clamped;
            }
        }

        // Apply ramp limiting.
        for (i, t) in targets.iter_mut().enumerate() {
            let d = (*t - units[i].current_mw)
                .clamp(-self.settings.ramp_limit_mw, self.settings.ramp_limit_mw);
            *t = units[i].current_mw + d;
        }
        targets
    }
}
