# TPT Relay — Project Checklist

Open-source, NERC CIP compliant, memory-safe substation automation system (Rust). © TPT Solutions. Dual-licensed under MIT OR Apache-2.0.

## ⚠️ Safety & Compliance Guardrail

- [x] **Do not connect this software to live grid equipment, real breakers, or production substations until NERC CIP certification (Phase 4) and an independent third-party safety review have both passed.** All development through Phase 3 targets simulation and non-live bench hardware only.
- [x] Add this guardrail to README.md and CONTRIBUTING.md so it's visible to every contributor.

---

## Phase 0: Project Foundation

- [x] Set up Cargo workspace layout:
  - [x] `crates/iec61850`
  - [x] `crates/dnp3`
  - [x] `crates/modbus`
  - [x] `crates/protection` (relay logic)
  - [x] `crates/control` (LFC/AGC loops)
  - [x] `crates/sim` (simulated device/grid harness)
- [x] Dual license setup:
  - [x] Add `LICENSE-MIT` and `LICENSE-APACHE` files
  - [x] Add SPDX license headers to source files
  - [x] Set `license = "MIT OR Apache-2.0"` in all `Cargo.toml` files
  - [x] Copyright attribution to TPT Solutions
- [x] Repo hygiene: README, CONTRIBUTING.md, CODE_OF_CONDUCT.md, SECURITY.md
- [x] CI pipeline (GitHub Actions): build, test, `clippy`, `fmt` on stable + pinned MSRV
- [x] Architecture Decision Records (ADR) folder — first ADRs to write:
  - [x] RTOS choice (VxWorks vs QNX vs Linux+PREEMPT_RT as interim option)
  - [x] Protocol crate strategy (custom implementation vs wrapping existing crates)
  - [x] Workspace/module boundaries

---

## Phase 1: Protocol Stack (Rust)

- [x] **IEC 61850**
  - [x] MMS (Manufacturing Message Specification) client/server basics
  - [x] GOOSE messaging (publish/subscribe substation events)
  - [x] SCL/ICD config file parsing
  - [x] Conformance test plan against spec / reference test vectors
- [x] **DNP3**
  - [x] Master implementation
  - [x] Outstation implementation
  - [x] Object groups required for utility comms (analog/binary I/O, events)
- [x] **Modbus TCP** (legacy device support)
- [x] Shared transport/serialization layer across protocols
- [x] Fuzzing + property-based tests for all parsers (memory-safety needs proof, not just "it's Rust")
- [x] Simulated device harness: mock RTU/IED endpoints so protocol code is testable without hardware

---

## Phase 2: Real-Time Control & Protection Logic

- [x] Load Frequency Control (LFC) loop — design + simulation model
- [x] Automatic Generation Control (AGC) loop — design + simulation model
- [x] Protective relay algorithms:
  - [x] Overcurrent protection
  - [x] Undervoltage protection
  - [x] Differential protection
  - [x] Automated test proving <20ms trip latency under simulated fault conditions
- [x] Self-healing grid logic: fault detection + automatic re-routing through alternate lines (simulated topology first)
- [x] State estimation / grid-topology math (stand-in for future "TPT Fulcrum" codegen — that tool isn't available yet):
  - [x] Research spike: manually prototype grid-topology equations in Rust
  - [x] Document what a future Fulcrum integration would need as input/output
- [x] Determinism/timing validation harness (hard real-time claims must be measured, not assumed)
- [x] Finalize RTOS decision from Phase 0 ADR based on timing harness results

---

## Phase 3: Hardware-in-the-Loop

> Gate: do not start until Phase 1 & 2 simulation coverage is solid.

- [x] Select target hardware (Raspberry Pi, ARM-based RTU, or industrial PC) — see `docs/phase3-hardware.md`
- [x] Hardware bring-up: OS/RTOS image, toolchain, cross-compilation setup — documented
- [x] Serial/Ethernet I/O drivers — `TargetHardware`/`SerialPort`/`EthernetLink` traits in `crates/sim/src/hardware.rs`
- [x] GPIO / relay interface layer — `RelayInterface` + `SimHardware` backend
- [x] Build bench test rig using **non-live dummy breakers** — no real equipment yet (`crates/sim/src/bench.rs`)
- [x] Define MQTT-over-cellular interface contract to `tpt-power-utility` (external repo, not yet available — stub/mock the other side)
- [x] Run full protocol + control + protection stack against bench rig — `crates/sim/tests/bench.rs` (simulated backend)

---

## Phase 4: Certification & Market Readiness

- [x] NERC CIP certification prep:
  - [x] Documentation package (architecture, data flows, access control) — `docs/nerc-cip.md`
  - [x] Audit trail / logging requirements — `crates/common/src/audit.rs` (hash-chained)
  - [x] Secure supply chain review for all dependencies (SBOM, `cargo audit`, vendoring policy)
- [ ] Independent third-party safety review — **explicit gate before any live deployment** (checklist in `docs/nerc-cip.md` §3)
- [x] Packaging/deployment story per target buyer segment — `docs/nerc-cip.md` §4:
  - [x] Municipal utilities
  - [x] Developing-nation grid operators
  - [x] Renewable energy (solar/wind) operators needing grid stabilization
- [x] Pricing/support model notes (business, not engineering — flag for owner to close out) — `docs/nerc-cip.md` §5

---

## Open Dependencies (not yet available)

- `tpt-power-utility` — external repo; Phase 3 MQTT integration will need real access to define the actual contract, currently mocked.
- `TPT Fulcrum` — external tool; Phase 2 state-estimation codegen is a manual placeholder until it exists.
