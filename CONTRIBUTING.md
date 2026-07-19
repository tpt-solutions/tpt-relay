# Contributing to TPT Relay

Thanks for your interest in TPT Relay. This project is safety-critical
infrastructure software, so we hold a high bar for correctness and process.

## ⚠️ Safety & Compliance Guardrail

**Do not connect this software to live grid equipment, real breakers, or
production substations until NERC CIP certification (Phase 4) and an independent
third-party safety review have both passed.** All development through Phase 3
targets simulation and non-live bench hardware only. If you are unsure whether
your change could affect live equipment, ask before proceeding.

## Licensing

By contributing, you agree that your contributions are licensed under
**MIT OR Apache-2.0**, matching the project. Every new source file must begin
with the SPDX header:

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions
```

and attribute copyright to **TPT Solutions**.

## Development workflow

1. Fork and create a feature branch.
2. Keep changes focused; one logical change per PR.
3. Run the local gate before opening a PR:
   ```sh
   cargo fmt --all
   cargo clippy --all-targets --workspace
   cargo test --workspace
   ```
4. Add or update tests for any behavior change. Protocol parsers need round-trip
   tests; protection logic needs trip/no-trip tests; control loops need a
   convergence test.
5. Open a PR describing the change, the safety impact, and how it was verified.

## Memory safety & `unsafe`

Rust's memory safety is a core selling point for NERC CIP cybersecurity review.
`unsafe` is **denied** by workspace lint policy. Do not introduce `unsafe`
without an explicit ADR and a written justification reviewed by a maintainer.

## Determinism & timing

Real-time claims must be measured. If you change protection or control code,
re-run `cargo bench --bench trip_latency` and confirm the trip-latency budget
(<20 ms) still holds.

## Dependency policy

All dependencies are reviewed for license compatibility and `cargo audit`
cleanliness. See [SECURITY.md](SECURITY.md) for the supply-chain policy.
