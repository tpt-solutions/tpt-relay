# ADR-0002: Protocol Crate Strategy

- **Status:** Accepted
- **Date:** 2026-07-19

## Context

The spec calls for native implementations of IEC 61850, DNP3, and Modbus. Two
strategies are possible:

1. **Wrap existing crates** (e.g. community DNP3/IEC 61850 libraries).
2. **Implement the required subset in-repo**, reusing a shared transport/serial
   layer (`crates/common`).

## Decision

We implement the protocol subsets **in-repo**, scoped to the messages and object
groups TPT Relay actually needs, on top of a shared, memory-safe transport/codec
layer in `crates/common`. Reasons:

- **Memory-safety proof is first-class.** NERC CIP cybersecurity review is far
  easier when the parser surface is small, auditable, and `unsafe`-free. Wrapping
  large third-party crates expands the audited attack surface.
- **No `unsafe`.** The workspace lint policy denies `unsafe`; in-repo parsers are
  written with bounded `ByteBuf` readers that make out-of-bounds impossible.
- **Determinism.** We control allocation and timing on the trip path.
- **Scope control.** We implement GOOSE + SCL/ICD (IEC 61850), the link +
  application fragments we use (DNP3), and MBAP/PDU (Modbus) — not the entire
  standards, which keeps the codebase maintainable.

Where a mature, permissively-licensed, `unsafe`-free crate would clearly reduce
risk (e.g. a future full MMS stack), we will revisit and document the exception
in a follow-up ADR. We do **not** accept copyleft (GPL/LGPL/AGPL) dependencies.

## Consequences

- More protocol code to own and test, but a smaller, auditable surface.
- Fuzzing / property tests are mandatory for every parser (tracked in Phase 1).
- Conformance is validated against reference vectors and the spec, not against a
  third-party library's behavior.
