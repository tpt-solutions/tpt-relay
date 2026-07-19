# ADR-0003: Workspace & Module Boundaries

- **Status:** Accepted
- **Date:** 2026-07-19

## Context

TPT Relay spans protocols, control loops, protection algorithms, simulation, and
(eventually) hardware interfaces. We need boundaries that keep the safety-critical
core small and dependency-light while allowing higher-level crates to use richer
ecosystems (async, serde, etc.).

## Decision

A Cargo workspace with one crate per concern:

| Crate | Responsibility | Key constraint |
|-------|----------------|----------------|
| `common` | Measurements, quality, timestamps, safe `ByteBuf` transport | No `unsafe`; minimal deps; usable in `no_std` later |
| `iec61850` | GOOSE model + SCL/ICD parser | `unsafe`-free; streaming XML |
| `dnp3` | Link + application frame/object model | `unsafe`-free |
| `modbus` | MBAP/PDU codec | `unsafe`-free |
| `protection` | Overcurrent / undervoltage / differential | Pure, allocation-light, deterministic |
| `control` | LFC/AGC loops + timing harness | Depends on `protection` only |
| `sim` | Mock IEDs, grid topology, deterministic harness | Test-only / bench support |

Dependency direction is strictly layered:
`common` ← `{iec61850, dnp3, modbus}`;
`common` ← `protection` ← `control`;
`common` ← `sim` (no upward deps).

Protocol crates never depend on `protection`/`control`; protection/control never
depend on protocol crates. This keeps the trip path free of network-stack
complexity and makes the <20 ms budget independently verifiable.

## Consequences

- The protection + control hot path has a tiny, reviewable dependency tree.
- Protocol crates are independently unit-testable and fuzzable.
- `sim` can depend on everything for end-to-end integration tests without
  creating cycles.
- Sharing types (measurements, errors) through `common` avoids divergent
  definitions across protocols.
