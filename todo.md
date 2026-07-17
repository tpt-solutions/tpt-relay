# TPT Relay — Project Checklist

Open-source, NERC CIP compliant, memory-safe substation automation system (Rust). © TPT Solutions. Dual-licensed under MIT OR Apache-2.0.

## ⚠️ Safety & Compliance Guardrail

- [ ] **Do not connect this software to live grid equipment, real breakers, or production substations until NERC CIP certification (Phase 4) and an independent third-party safety review have both passed.** All development through Phase 3 targets simulation and non-live bench hardware only.
- [ ] Add this guardrail to README.md and CONTRIBUTING.md so it's visible to every contributor.

---

## Phase 0: Project Foundation

- [ ] Set up Cargo workspace layout:
  - [ ] `crates/iec61850`
  - [ ] `crates/dnp3`
  - [ ] `crates/modbus`
  - [ ] `crates/protection` (relay logic)
  - [ ] `crates/control` (LFC/AGC loops)
  - [ ] `crates/sim` (simulated device/grid harness)
- [ ] Dual license setup:
  - [ ] Add `LICENSE-MIT` and `LICENSE-APACHE` files
  - [ ] Add SPDX license headers to source files
  - [ ] Set `license = "MIT OR Apache-2.0"` in all `Cargo.toml` files
  - [ ] Copyright attribution to TPT Solutions
- [ ] Repo hygiene: README, CONTRIBUTING.md, CODE_OF_CONDUCT.md, SECURITY.md
- [ ] CI pipeline (GitHub Actions): build, test, `clippy`, `fmt` on stable + pinned MSRV
- [ ] Architecture Decision Records (ADR) folder — first ADRs to write:
  - [ ] RTOS choice (VxWorks vs QNX vs Linux+PREEMPT_RT as interim option)
  - [ ] Protocol crate strategy (custom implementation vs wrapping existing crates)
  - [ ] Workspace/module boundaries

---

## Phase 1: Protocol Stack (Rust)

- [ ] **IEC 61850**
  - [ ] MMS (Manufacturing Message Specification) client/server basics
  - [ ] GOOSE messaging (publish/subscribe substation events)
  - [ ] SCL/ICD config file parsing
  - [ ] Conformance test plan against spec / reference test vectors
- [ ] **DNP3**
  - [ ] Master implementation
  - [ ] Outstation implementation
  - [ ] Object groups required for utility comms (analog/binary I/O, events)
- [ ] **Modbus TCP** (legacy device support)
- [ ] Shared transport/serialization layer across protocols
- [ ] Fuzzing + property-based tests for all parsers (memory-safety needs proof, not just "it's Rust")
- [ ] Simulated device harness: mock RTU/IED endpoints so protocol code is testable without hardware

---

## Phase 2: Real-Time Control & Protection Logic

- [ ] Load Frequency Control (LFC) loop — design + simulation model
- [ ] Automatic Generation Control (AGC) loop — design + simulation model
- [ ] Protective relay algorithms:
  - [ ] Overcurrent protection
  - [ ] Undervoltage protection
  - [ ] Differential protection
  - [ ] Automated test proving <20ms trip latency under simulated fault conditions
- [ ] Self-healing grid logic: fault detection + automatic re-routing through alternate lines (simulated topology first)
- [ ] State estimation / grid-topology math (stand-in for future "TPT Fulcrum" codegen — that tool isn't available yet):
  - [ ] Research spike: manually prototype grid-topology equations in Rust
  - [ ] Document what a future Fulcrum integration would need as input/output
- [ ] Determinism/timing validation harness (hard real-time claims must be measured, not assumed)
- [ ] Finalize RTOS decision from Phase 0 ADR based on timing harness results

---

## Phase 3: Hardware-in-the-Loop

> Gate: do not start until Phase 1 & 2 simulation coverage is solid.

- [ ] Select target hardware (Raspberry Pi, ARM-based RTU, or industrial PC)
- [ ] Hardware bring-up: OS/RTOS image, toolchain, cross-compilation setup
- [ ] Serial/Ethernet I/O drivers
- [ ] GPIO / relay interface layer
- [ ] Build bench test rig using **non-live dummy breakers** — no real equipment yet
- [ ] Define MQTT-over-cellular interface contract to `tpt-power-utility` (external repo, not yet available — stub/mock the other side)
- [ ] Run full protocol + control + protection stack against bench rig

---

## Phase 4: Certification & Market Readiness

- [ ] NERC CIP certification prep:
  - [ ] Documentation package (architecture, data flows, access control)
  - [ ] Audit trail / logging requirements
  - [ ] Secure supply chain review for all dependencies (SBOM, `cargo audit`, vendoring policy)
- [ ] Independent third-party safety review — **explicit gate before any live deployment**
- [ ] Packaging/deployment story per target buyer segment:
  - [ ] Municipal utilities
  - [ ] Developing-nation grid operators
  - [ ] Renewable energy (solar/wind) operators needing grid stabilization
- [ ] Pricing/support model notes (business, not engineering — flag for owner to close out)

---

## Open Dependencies (not yet available)

- `tpt-power-utility` — external repo; Phase 3 MQTT integration will need real access to define the actual contract, currently mocked.
- `TPT Fulcrum` — external tool; Phase 2 state-estimation codegen is a manual placeholder until it exists.
