// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Deterministic timing / determinism harness.
//!
//! Hard real-time claims (e.g. "protection trips in <20 ms") must be *measured*,
//! not assumed. This module wraps an operation, records its wall-clock cost
//! with a monotonic clock, and aggregates worst-case / average stats. The
//! protection latency benchmark in `benches/` uses [`TimingHarness`] to prove
//! the trip-budget claim under simulated fault conditions.

use std::time::{Duration, Instant};

/// Aggregated timing statistics for a repeatedly-measured operation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Measured {
    pub count: u64,
    pub total: Duration,
    pub min: Duration,
    pub max: Duration,
    /// Running mean (ns) to avoid storing every sample.
    mean_ns: f64,
}

impl Measured {
    /// Record one sample duration and update aggregates.
    pub fn record(&mut self, d: Duration) {
        if self.count == 0 {
            self.min = d;
            self.max = d;
            self.mean_ns = d.as_secs_f64() * 1e9;
        } else {
            self.min = self.min.min(d);
            self.max = self.max.max(d);
            let ns = d.as_secs_f64() * 1e9;
            self.mean_ns += (ns - self.mean_ns) / (self.count as f64 + 1.0);
        }
        self.count += 1;
        self.total += d;
    }

    /// Mean sample duration.
    pub fn mean(&self) -> Duration {
        Duration::from_nanos(self.mean_ns as u64)
    }
}

/// A harness wrapping an operation `F` returning `R`.
pub struct TimingHarness<F, R> {
    op: F,
    stats: Measured,
    _marker: std::marker::PhantomData<R>,
}

impl<F, R> TimingHarness<F, R>
where
    F: FnMut() -> R,
{
    pub fn new(op: F) -> Self {
        Self {
            op,
            stats: Measured::default(),
            _marker: std::marker::PhantomData,
        }
    }

    /// Run the operation once, record its timing, return its result.
    pub fn run(&mut self) -> R {
        let start = Instant::now();
        let r = (self.op)();
        self.stats.record(start.elapsed());
        r
    }

    /// Statistics collected so far.
    pub fn stats(&self) -> Measured {
        self.stats
    }

    /// Worst-case sample observed.
    pub fn worst(&self) -> Duration {
        self.stats.max
    }

    /// Whether all recorded samples are within `budget`.
    pub fn within_budget(&self, budget: Duration) -> bool {
        self.stats.max <= budget
    }
}
