# Phase 3 — Hardware-in-the-Loop

Gate (from todo.md): do not start until Phase 1 & 2 simulation coverage is solid.
The protocol, control, and protection stacks are now exercised end-to-end in
simulation (see `crates/sim/tests/bench.rs`). This document records the Phase 3
hardware decisions and the abstraction boundary the code uses.

> **Safety:** No live grid equipment, real breakers, or production substations
> are connected at any Phase 3 step. The bench rig uses **non-live dummy
> breakers** modeled as coils/contacts in `crates/sim/src/hardware.rs`. Live
> deployment is an explicit Phase 4 gate behind an independent third-party
> safety review.

## 1. Target hardware selection

Selected target profile: **Raspberry Pi (or equivalent ARM Cortex-A SBC)** as the
Phase 3 bench platform, with an industrial I/O HAT for relay coils and
RS-485/serial. Rationale:

- Cheap, ubiquitous, and sufficient to *measure* the trip budget on real ARM
  silicon under PREEMPT_RT.
- ARM Cortex-A + a future `no_std`/RTOS port (VxWorks/QNX, ADR-0001) keeps the
  buyer-driven path open without blocking development.
- For production buyers (municipal utilities, developing-nation grids, renewables)
  the same code targets industrial PCs / ARM-based RTUs — see Phase 4 packaging.

Alternative considered: industrial PC (x86). Better compute, but the Pi is the
cheaper bring-up target and the software is platform-agnostic via the
`TargetHardware` trait.

## 2. Hardware bring-up

- **OS/RTOS image:** Raspberry Pi OS (Debian) + `PREEMPT_RT` kernel, OR
  Linux/PREEMPT_RT on the industrial PC. (VxWorks/QNX deferred per ADR-0001.)
- **Toolchain:** `armv7-unknown-linux-gnueabihf` / `aarch64` cross toolchain;
  `cargo build --target` for the bench SBC. MSRV pinned at `1.85` (see
  workspace `Cargo.toml`).
- **Cross-compilation:** `cargo build --release --target aarch64-unknown-linux-gnu`
  after installing the linker; CI pins the same MSRV.

## 3. I/O driver boundary

All hardware access goes through the traits in `crates/sim/src/hardware.rs`:

- `RelayInterface` — GPIO trip/close coils + status contacts.
- `SerialPort` — RS-232/485 for legacy DNP3/Modbus.
- `EthernetLink` — socket for IEC 61850 / DNP3-IP.
- `TargetHardware` — bundles the above behind a runtime-selected profile.

The **default backend is `SimHardware`** (in-memory, loopback pipes), which is
what CI and the bench simulator exercise. A real `RaspberryPiHardware` backend
implements the same traits against the actual GPIO/SPI/UART devices and is the
only place hardware-specific `std`/driver code may live.

## 4. Bench test rig

`crates/sim/src/bench.rs` defines `BenchRig`, which:

1. builds a single-feeder topology (`Source → Bus → Load`) with a `MockIed` and
   a `SimHardware` breaker,
2. injects a fault current sample,
3. runs the protection evaluation under `TimingHarness`,
4. commands the dummy breaker coil on trip, and
5. records worst-case trip latency in a `BenchReport`.

`crates/sim/tests/bench.rs` is the automated Phase 3 gate: it asserts the feeder
trips and isolates on fault, stays stable under normal load, and that the
worst-case latency stays within `TRIP_BUDGET` (20 ms).

## 5. Remaining Phase 3 work

- [ ] Flash PREEMPT_RT image to a physical Pi; run `BenchRig` on-device and
      capture `BenchReport` numbers (currently simulated).
- [ ] Implement `RaspberryPiHardware` (real GPIO/SPI/UART) behind `TargetHardware`.
- [ ] Capture a real GOOSE/MMS/DNP3/Modbus frame exchange against a loopback or
      reference device and diff against `docs/conformance/iec61850.md` vectors.
- [ ] Replace dummy breakers with a physical non-live test rig (lamp/indicator
      load) — still no real grid connection.
