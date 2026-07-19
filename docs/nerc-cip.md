# Phase 4 — NERC CIP Certification & Market Readiness

This document consolidates the Phase 4 deliverables for NERC CIP certification
prep and go-to-market. Items marked **TODO (owner)** need non-engineering input
and are flagged for the project owner to close out.

## 1. Documentation package (architecture, data flows, access control)

The following package is assembled from the repository:

| Artifact | Source |
|----------|--------|
| System architecture | `README.md`, `spec.txt`, crate `lib.rs` module docs |
| Protocol data flows | `docs/conformance/iec61850.md`, `docs/fuzzing.md` |
| Memory-safety evidence | `docs/fuzzing.md`, `RUSTFLAGS="-D warnings"`, `unsafe_code = "deny"` |
| Determinism / trip budget | `crates/control/src/timing.rs`, `crates/protection/tests/elements.rs` |
| Hardware abstraction & HIL | `docs/phase3-hardware.md`, `crates/sim/src/bench.rs` |
| Audit trail design | `crates/common/src/audit.rs`, §2 below |
| Supply-chain review | `scripts/gen-sbom.sh`, `cargo audit` (CI), `docs/adr/0002` |
| ADRs (key decisions) | `docs/adr/0001` (RTOS), `0002` (protocol strategy), `0003` |

**Access control narrative (CIP-004/005/007):** all security-relevant actions
are emitted to the hash-chained `AuditLog` (`AuditCategory::{Access, ConfigChange,
TripCommand, ...}`). The relay exposes no remote configuration change path that
bypasses the audit log. Authentication is out of scope for the simulation phase
and is a **Phase 4 certification task** (TODO: define authn before any network
exposure).

## 2. Audit trail / logging requirements

Implemented in `crates/common/src/audit.rs`:

- **Append-only, hash-chained** records (`AuditEvent`) with a monotonic `seq`,
  UTC timestamp, category, actor, and detail.
- **Tamper-evidence:** each event chains the previous event's SHA-256, and
  `AuditLog::verify_chain()` detects any break. SHA-256 is implemented inline
  (no external crypto dependency) and verified against the FIPS test vector.
- **Categories** cover trip commands, config changes, sessions, fault
  detection, self-healing re-routes, and access events — the CIP-relevant set.
- **Retention:** optional in-memory cap via `with_capacity`; the chain hash is
  preserved so dropped events do not weaken tamper-evidence of retained ones.

Recommended deployment addition (TODO): persist the log to write-once media /
a remote collector so it survives device compromise.

## 3. Independent third-party safety review — explicit gate

> **GATE:** No live grid equipment, real breakers, or production substation is
> connected until **both** of the following pass:
> 1. NERC CIP certification prep (this package) is complete, and
> 2. An **independent third-party safety review** of the protection/trip path
>    and the hardware abstraction layer has been completed and signed off.

The safety review must specifically cover:
- the trip-decision path (`crates/protection`) and its measured latency budget,
- the `TargetHardware` boundary (`crates/sim/src/hardware.rs`) to confirm no
  code path can actuate live equipment outside the audited command path,
- failure modes (lost GOOSE, stuck breaker, watchdog) and their safe states.

This gate is **not** automatically satisfied by passing CI. It is a human
sign-off recorded here as a checklist item.

## 4. Packaging / deployment per buyer segment

| Segment | Deployment story |
|---------|------------------|
| Municipal utilities | Drop-in Linux/PREEMPT_RT image on an industrial PC or Pi-class RTU; MQTT-over-cellular uplink to `tpt-power-utility` (stubbed in `crates/sim/src/mqtt_cell.rs`). Target: automate a substation for ~$5k vs $1M proprietary. |
| Developing-nation grid operators | Same image, offline-tolerant; minimal connectivity; documented bench bring-up (`docs/phase3-hardware.md`). |
| Renewable (solar/wind) | Grid-stabilization focus: LFC/AGC loops (`crates/control`) + state estimation (`crates/sim/src/state_estimation.rs`) for freq/watt support. |

Packaging artifact: a reproducible release image + SBOM (`scripts/gen-sbom.sh`).
Cross-compilation targets (armv7/aarch64) are buildable from the pinned MSRV.

## 5. Pricing / support model — **TODO (owner)**

Business, not engineering. Flagged for the owner to close out. Suggested
placeholders:
- Hardware + image bundle (one-time).
- Per-substation annual support / certification maintenance.
- Optional independent safety-review facilitation (pass-through).

## 6. Open dependencies (not yet available)

- `tpt-power-utility` — external repo; MQTT integration is mocked
  (`crates/sim/src/mqtt_cell.rs`). Real contract depends on that repo.
- `TPT Fulcrum` — external codegen tool; state estimation is a manual prototype
  (`docs/fulcrum-integration.md`).
