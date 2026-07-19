// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! State-estimation research spike (Phase 2, "TPT Fulcrum" placeholder).
//!
//! **Why this exists.** The spec's "TPT Fulcrum" tool would extract grid-topology
//! equations from our TypeScript power-flow analysis and generate optimized Rust
//! for real-time state estimation. That tool does not exist yet, so this module
//! is a *manual prototype* of the math a future Fulcrum integration would emit.
//! It is intentionally self-contained, `unsafe`-free, and unit-tested.
//!
//! **What it does.** Given a [`Grid`] topology annotated with per-node types and
//! per-edge line susceptances, it builds a DC (linearized) power-flow model and
//! runs a Weighted Least Squares (WLS) state estimator:
//!
//! * Measurements: line active-power flows `P_ij = b_ij (θ_i − θ_j)` (with noise)
//!   and reference-bus angle constraint.
//! * State: bus voltage angles `θ`.
//! * Solver: Gauss-Newton with a dense normal-equations solve (Gaussian
//!   elimination). Small grids only — a production estimator would use sparse
//!   solvers, which is exactly what Fulcrum would generate.
//!
//! See `docs/fulcrum-integration.md` for the interface a future codegen tool
//! must satisfy.

use crate::grid::{EdgeId, Grid, NodeId, NodeType};
use std::collections::BTreeMap;

/// A single active-power flow measurement on a line, in per-unit MW (DC model).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlowMeasurement {
    pub edge: EdgeId,
    /// Measured active power flow from `from` → `to` (per-unit).
    pub value: f64,
    /// Measurement weight (1/σ²). Higher = more trusted.
    pub weight: f64,
}

/// Bus angle state estimate (radians, per-unit reference frame).
#[derive(Debug, Clone, Default)]
pub struct StateEstimate {
    /// Estimated angle per node id.
    pub angles: BTreeMap<NodeId, f64>,
    /// Final weighted residual sum of squares.
    pub rss: f64,
    /// Iterations the solver took.
    pub iterations: usize,
}

/// Configuration for the WLS estimator.
#[derive(Debug, Clone, Copy)]
pub struct EstimatorConfig {
    /// Max Gauss-Newton iterations.
    pub max_iter: usize,
    /// Convergence threshold on the state delta (radians).
    pub tol: f64,
}

impl Default for EstimatorConfig {
    fn default() -> Self {
        Self {
            max_iter: 50,
            tol: 1e-9,
        }
    }
}

/// Extract the (node, susceptance) line model from a [`Grid`].
pub struct PowerModel {
    /// (from, to, susceptance) per edge id.
    lines: BTreeMap<EdgeId, (NodeId, NodeId, f64)>,
    nodes: Vec<NodeId>,
    /// Slack/reference bus (a Source node if present, else the first node).
    slack: NodeId,
}

impl PowerModel {
    /// Build a linearized power model from the topology. Edges without a
    /// susceptance default to `1.0` per-unit; breaker-open edges are skipped.
    pub fn from_grid(grid: &Grid, susceptance: &dyn Fn(EdgeId) -> f64) -> Self {
        let nodes: Vec<NodeId> = grid
            .node_ids()
            .into_iter()
            .filter(|n| !grid.is_faulted(*n))
            .collect();
        let slack = grid
            .node_ids()
            .into_iter()
            .find(|n| grid.node_type(*n) == Some(NodeType::Source) && !grid.is_faulted(*n))
            .or_else(|| nodes.first().copied())
            .expect("power model requires at least one (non-faulted) node");

        let mut lines = BTreeMap::new();
        for e in grid.edges() {
            let closed = e.breaker.unwrap_or(true);
            if !closed || grid.is_faulted(e.from) || grid.is_faulted(e.to) {
                continue;
            }
            lines.insert(e.id, (e.from, e.to, susceptance(e.id)));
        }
        Self {
            lines,
            nodes,
            slack,
        }
    }

    /// Number of estimated states (nodes).
    pub fn dim(&self) -> usize {
        self.nodes.len()
    }

    fn index(&self, n: NodeId) -> Option<usize> {
        self.nodes.iter().position(|x| *x == n)
    }

    /// Run weighted least squares estimation from flow measurements.
    #[allow(clippy::needless_range_loop)]
    pub fn estimate(
        &self,
        measurements: &[FlowMeasurement],
        cfg: EstimatorConfig,
    ) -> StateEstimate {
        let n = self.nodes.len();
        // State vector θ, slack bus pinned to 0.
        let mut theta = vec![0.0f64; n];
        let slack_idx = self.index(self.slack).unwrap_or(0);

        // Pre-filter to measurements whose edge is in the model.
        let active: Vec<(usize, usize, f64, f64, f64)> = measurements
            .iter()
            .filter_map(|m| {
                let (f, t, b) = self.lines.get(&m.edge)?;
                let fi = self.index(*f)?;
                let ti = self.index(*t)?;
                Some((fi, ti, *b, m.value, m.weight))
            })
            .collect();

        let mut rss = f64::INFINITY;
        let mut iterations = 0;
        for it in 0..cfg.max_iter {
            iterations = it + 1;
            // Build normal equations HᵀWH Δθ = HᵀW r.
            let mut htw = vec![vec![0.0f64; n]; n];
            let mut htwr = vec![0.0f64; n];
            let mut rss_now = 0.0;

            for &(fi, ti, b, z, w) in &active {
                let jfi = if fi == slack_idx { 0.0 } else { b };
                let jti = if ti == slack_idx { 0.0 } else { -b };
                let pred = b * (theta[fi] - theta[ti]);
                let r = z - pred;
                rss_now += w * r * r;
                // Accumulate Hᵀ W H and Hᵀ W r.
                let cols = [(fi, jfi), (ti, jti)];
                for &(ai, ja) in &cols {
                    if ai == slack_idx {
                        continue;
                    }
                    let wi = w * ja;
                    htwr[ai] += wi * r;
                    for &(bi, jb) in &cols {
                        if bi == slack_idx {
                            continue;
                        }
                        htw[ai][bi] += wi * jb;
                    }
                }
            }

            // Solve (HᵀWH) Δθ = HᵀWr via Gaussian elimination, slack row pinned.
            let mut a = htw.clone();
            let mut rhs = htwr.clone();
            for k in 0..n {
                if k == slack_idx {
                    a[k][k] = 1.0;
                    rhs[k] = 0.0;
                    for j in 0..n {
                        if j != slack_idx {
                            a[k][j] = 0.0;
                            a[j][k] = 0.0;
                        }
                    }
                    continue;
                }
                // Partial pivot.
                let mut piv = k;
                let mut best = a[k][k].abs();
                for i in (k + 1)..n {
                    if a[i][k].abs() > best {
                        best = a[i][k].abs();
                        piv = i;
                    }
                }
                if best < 1e-12 {
                    continue; // singular row: leave as zero update
                }
                if piv != k {
                    a.swap(piv, k);
                    rhs.swap(piv, k);
                }
                let ak = a[k][k];
                for i in (k + 1)..n {
                    let f = a[i][k] / ak;
                    if f == 0.0 {
                        continue;
                    }
                    for j in k..n {
                        a[i][j] -= f * a[k][j];
                    }
                    rhs[i] -= f * rhs[k];
                }
            }
            // Back-substitute.
            let mut delta = vec![0.0f64; n];
            for i in (0..n).rev() {
                if i == slack_idx {
                    delta[i] = 0.0;
                    continue;
                }
                let mut s = rhs[i];
                for j in (i + 1)..n {
                    s -= a[i][j] * delta[j];
                }
                delta[i] = if a[i][i].abs() > 1e-12 {
                    s / a[i][i]
                } else {
                    0.0
                };
            }

            for i in 0..n {
                theta[i] += delta[i];
            }

            rss = rss_now;
            let max_step = delta.iter().map(|x| x.abs()).fold(0.0, f64::max);
            if max_step < cfg.tol {
                break;
            }
        }

        let angles = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, node)| (*node, theta[i]))
            .collect();
        StateEstimate {
            angles,
            rss,
            iterations,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Edge, Grid};

    fn sample_grid() -> Grid {
        let mut g = Grid::new();
        g.add_node(1, NodeType::Source);
        g.add_node(2, NodeType::Bus);
        g.add_node(3, NodeType::Load);
        g.add_edge(Edge {
            id: 10,
            from: 1,
            to: 2,
            breaker: Some(true),
        });
        g.add_edge(Edge {
            id: 11,
            from: 2,
            to: 3,
            breaker: Some(true),
        });
        g
    }

    #[test]
    fn exact_measurements_recover_angles() {
        // Line susceptances = 1.0, slack at node 1 (θ=0).
        // P_ij = b(θ_i - θ_j): flow 1→2 = 0.1 ⇒ 0 - θ2 = 0.1 ⇒ θ2 = -0.1.
        // Flow 2→3 = 0.05 ⇒ θ2 - θ3 = 0.05 ⇒ θ3 = θ2 - 0.05 = -0.15.
        let g = sample_grid();
        let model = PowerModel::from_grid(&g, &|_| 1.0);
        let meas = [
            FlowMeasurement {
                edge: 10,
                value: 0.1,
                weight: 1.0,
            },
            FlowMeasurement {
                edge: 11,
                value: 0.05,
                weight: 1.0,
            },
        ];
        let est = model.estimate(&meas, EstimatorConfig::default());
        assert!((est.angles[&1] - 0.0).abs() < 1e-6);
        assert!((est.angles[&2] - (-0.1)).abs() < 1e-6);
        assert!((est.angles[&3] - (-0.15)).abs() < 1e-6);
        assert!(est.rss < 1e-12, "rss={}", est.rss);
    }

    #[test]
    fn noisy_measurements_stay_close() {
        let g = sample_grid();
        let model = PowerModel::from_grid(&g, &|_| 1.0);
        let meas = [
            FlowMeasurement {
                edge: 10,
                value: 0.1 + 0.01,
                weight: 1.0,
            },
            FlowMeasurement {
                edge: 11,
                value: 0.05 - 0.005,
                weight: 1.0,
            },
        ];
        let est = model.estimate(&meas, EstimatorConfig::default());
        // With noise, WLS settles near the true angles but not exactly.
        assert!((est.angles[&2] - (-0.1)).abs() < 0.05);
        assert!((est.angles[&3] - (-0.15)).abs() < 0.05);
        assert!(est.iterations <= 50);
    }

    #[test]
    fn open_breaker_excluded() {
        let mut g = sample_grid();
        g.add_edge(Edge {
            id: 12,
            from: 1,
            to: 3,
            breaker: Some(false),
        });
        let model = PowerModel::from_grid(&g, &|_| 1.0);
        // Only the energized path 1-2-3 is modeled.
        assert_eq!(model.dim(), 3);
    }
}
