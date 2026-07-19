# TPT Relay

**Open-source, memory-safe substation automation system.**
© TPT Solutions. Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).

TPT Relay is a NERC CIP–targeted substation automation system written in Rust. It
implements the protocol stack (IEC 61850, DNP3, Modbus TCP), real-time control
loops (LFC/AGC), and protective relay logic (overcurrent, undervoltage,
differential) needed to monitor and protect distribution/subtransmission grids.

## ⚠️ Safety & Compliance Guardrail

**Do not connect this software to live grid equipment, real breakers, or
production substations until NERC CIP certification (Phase 4) and an independent
third-party safety review have both passed.** All development through Phase 3
targets simulation and non-live bench hardware only.

This guardrail is repeated in [CONTRIBUTING.md](CONTRIBUTING.md) so every
contributor sees it.

## Status

| Phase | Scope | Status |
|-------|-------|--------|
| 0 | Project foundation (workspace, licensing, CI, ADRs) | ✅ In progress |
| 1 | Protocol stack (IEC 61850 / DNP3 / Modbus) | ✅ Core models implemented |
| 2 | Real-time control & protection logic | ✅ Algorithms + <20 ms trip proof |
| 3 | Hardware-in-the-Loop (bench rig) | 🔶 Bench rig + HIL abstraction implemented; on-device run TODO |
| 4 | NERC CIP certification & market readiness | 🔶 Doc package + audit trail implemented; safety review is a gate |

## Workspace layout

```
crates/
  common      Shared primitives: measurements, quality, timestamps, safe transport
  iec61850    IEC 61850 — GOOSE messaging + SCL/ICD config parsing
  dnp3        DNP3 — master + outstation link/application model
  modbus      Modbus TCP — MBAP + PDU codec for legacy devices
  protection  Protective relay algorithms (overcurrent / undervoltage / differential)
  control     LFC / AGC loops + determinism/timing harness
  sim         Simulated devices, grid topology & self-healing, deterministic harness
```

## Building & testing

```sh
cargo build --workspace
cargo test  --workspace
cargo clippy --all-targets --workspace
cargo fmt   --all --check
```

### Trip-latency proof

The protective-relay trip budget (<20 ms) is *measured*, not assumed:

```sh
cargo bench --bench trip_latency
```

The `TimingHarness` records per-sample cost; the benchmark asserts the steady-state
mean stays within budget. On a typical host the full overcurrent + undervoltage +
differential evaluation runs in tens of nanoseconds per sample.

## Architecture

See [`docs/adr/`](docs/adr/) for Architecture Decision Records:

- [ADR-0001](docs/adr/0001-rtos-choice.md) — RTOS choice
- [ADR-0002](docs/adr/0002-protocol-crate-strategy.md) — protocol crate strategy
- [ADR-0003](docs/adr/0003-workspace-boundaries.md) — workspace/module boundaries

## Documentation & compliance

- [IEC 61850 conformance plan](docs/conformance/iec61850.md)
- [Fuzzing & property-based testing](docs/fuzzing.md)
- [TPT Fulcrum integration contract](docs/fulcrum-integration.md)
- [Phase 3 hardware-in-the-Loop](docs/phase3-hardware.md)
- [NERC CIP package, audit trail & safety gate](docs/nerc-cip.md)

## Licensing

Every source file carries an SPDX header
(`SPDX-License-Identifier: MIT OR Apache-2.0`) and is © TPT Solutions. See
[LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). By contributing you agree to license your
work under MIT OR Apache-2.0.

## Security

See [SECURITY.md](SECURITY.md) for vulnerability reporting and the supply-chain
review policy (SBOM, `cargo audit`, vendoring).

## Code of Conduct

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).
