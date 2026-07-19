# ADR-0001: RTOS Choice

- **Status:** Proposed (interim decision; revisit after Phase 2 timing harness)
- **Date:** 2026-07-19

## Context

TPT Relay must meet hard real-time constraints — most importantly a protective
trip decision in **< 20 ms** from fault detection. The spec lists VxWorks or QNX
as the target RTOS.

## Decision

For **Phase 0–3 development and simulation**, we target **Linux + PREEMPT_RT**
as the interim execution environment. Rationale:

- Free / open-source, so the whole stack is developable and CI-testable today
  without procurement.
- PREEMPT_RT provides bounded latencies sufficient to *measure and prove* the
  trip budget on bench hardware.
- It keeps the door open: the codebase is written in 100% safe Rust with no
  OS-specific assumptions beyond the `tokio`-free, allocation-light core used by
  the protection path.

A final commitment to **VxWorks** or **QNX** is deferred to the end of Phase 2,
when the determinism/timing harness (`crates/control/src/timing.rs`) and the
Phase 3 bench rig give measurable evidence to choose. The selected RTOS must
demonstrate, on representative hardware, that the worst-case protection
evaluation + I/O latency stays under budget.

## Consequences

- Phase 1–3 run on Linux/PREEMPT_RT; no VxWorks/QNX licenses needed yet.
- We must avoid APIs that don't port cleanly (e.g. blocking syscalls in the
  trip path). The `no_std`-friendly core (`crates/common`, `crates/protection`)
  stays free of `std::time::Instant` in the hot path where feasible.
- Final RTOS choice is a explicit Phase 2 gate (see todo.md Phase 2 final item).
