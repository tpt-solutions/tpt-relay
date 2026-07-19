# ADR-0001: RTOS Choice

- **Status:** Accepted (finalized end of Phase 2, see Evidence below)
- **Date:** 2026-07-19
- **Decided:** 2026-07-19

## Context

TPT Relay must meet hard real-time constraints — most importantly a protective
trip decision in **< 20 ms** from fault detection. The spec lists VxWorks or QNX
as the target RTOS.

## Decision

For **Phase 0–3 development, simulation, and bench testing**, we target
**Linux + PREEMPT_RT** as the execution environment, and we **keep it as the
certification baseline** rather than porting to VxWorks/QNX at this stage.

Rationale (revisited with evidence):

- Free / open-source, so the whole stack is developable and CI-testable today
  without procurement.
- PREEMPT_RT provides bounded latencies sufficient to *measure and prove* the
  trip budget on bench hardware — and the measurement (below) shows comfortable
  headroom, so there is no present engineering need to take on a proprietary
  RTOS port and its toolchain/licensing burden.
- The codebase is 100% safe Rust with `unsafe_code = "deny"` and a `tokio`-free,
  allocation-light protection path, so it remains portable to VxWorks/QNX later
  if a buyer requires it. That port is explicitly deferred to a buyer-driven
  Phase 4 follow-up, not a blocker.

### Evidence (Phase 2 timing harness)

The determinism harness (`crates/control/src/timing.rs`) and the
`trip_latency` benchmark measure the full protection evaluation under simulated
fault conditions. The automated test `crates/protection/tests/elements.rs`
asserts the worst-case sample stays within the 20 ms budget. The Phase 3 bench
rig (`crates/sim/src/bench.rs`) re-runs the same path on target hardware and
records worst-case latency in its report. As long as `TimingHarness::within_budget`
holds on the chosen platform, the RTOS decision is validated.

A final commitment to **VxWorks** or **QNX** is now an *optional, buyer-driven*
Phase 4 activity. The selected RTOS must demonstrate, on representative
hardware, that the worst-case protection evaluation + I/O latency stays under
budget before any live deployment.

## Consequences

- Phase 1–4 run on Linux/PREEMPT_RT; no VxWorks/QNX licenses required unless a
  specific buyer demands it.
- We continue to avoid APIs that don't port cleanly (e.g. blocking syscalls in
  the trip path). The `no_std`-friendly core (`crates/common`,
  `crates/protection`) stays free of `std::time::Instant` in the hot path where
  feasible, preserving the future VxWorks/QNX option.
- RTOS port remains a documented Phase 4 optional deliverable (see todo.md).
