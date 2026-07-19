# TPT Fulcrum Integration — Interface Contract

**Status:** Placeholder. The `TPT Fulcrum` code-generation tool described in the
spec does not exist yet. This document records what a future Fulcrum integration
would need to consume and produce, based on the manual prototype in
`crates/sim/src/state_estimation.rs`.

## Context

The spec's Phase 2 strategy: *"Point TPT Fulcrum at your TypeScript power-flow
analysis logic. Extract the grid topology equations into a Knowledge Graph.
Generate optimized Rust for real-time state estimation."* Until Fulcrum exists,
`state_estimation.rs` is the hand-written stand-in.

## What Fulcrum would consume (inputs)

1. **Topology** — a `Grid` (nodes + edges with `breaker` state), already produced
   by the simulation harness and the bench rig.
2. **Line parameters** — a `susceptance` (and, for a full AC estimator,
   resistance) per edge id. In the manual prototype this is a `Fn(EdgeId) -> f64`.
3. **Measurements** — `FlowMeasurement { edge, value, weight }` per telemetry point
   (line power flows, injection measurements). Measurement weights are `1/σ²`.
4. **Reference bus** — the `Source` node (slack) whose angle is pinned to 0.

## What Fulcrum would produce (outputs)

A drop-in replacement for `PowerModel::estimate` that:

- Implements the same `StateEstimate { angles, rss, iterations }` return type so
  callers (`control` LFC/AGC loops, `sim` harness) are unchanged.
- Uses **sparse** linear algebra (the manual prototype uses a dense `n×n`
  Gaussian elimination, which is only suitable for lab-scale grids). Fulcrum's
  value-add is generating the sparsity-aware solver and the Jacobian assembly
  from the topology knowledge graph.
- Preserves the `unsafe_code = "deny"` invariant and the bounded-allocation
  discipline required for the RTOS target.

## Acceptance criteria for the generated code

- Numerically equivalent to the manual prototype within `1e-9` RSS on the
  `state_estimation` tests.
- No `unsafe`; passes `cargo clippy -- -D warnings` and the fuzzing/property
  suite.
- Deterministic: same inputs → same outputs, measurable under the timing harness
  so the WLS solve fits the control-loop budget.

## Migration path

1. Keep `state_estimation.rs` as the *reference* implementation and test oracle.
2. When Fulcrum lands, generate `crates/sim/src/state_estimation_gen.rs` behind a
   feature flag (`fulcrum`) and add a `#[cfg(feature="fulcrum")]` switch in
   `PowerModel::estimate`.
3. CI runs both implementations against the same `tests` and fails on divergence.
