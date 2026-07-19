// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Hardware abstraction layer for Hardware-in-the-Loop (Phase 3).
//!
//! These traits define the I/O surface TPT Relay needs on target hardware:
//!
//! * [`RelayInterface`] — GPIO-level control/feedback of breaker coils (trip/
//!   close) and status contacts. On real hardware this talks to an isolating
//!   digital I/O chip; here it is modelled so the **bench rig uses non-live
//!   dummy breakers** — no real equipment is ever actuated.
//! * [`SerialPort`] / [`EthernetLink`] — serial and Ethernet I/O drivers used by
//!   the DNP3 / Modbus / IEC 61850 transports.
//! * [`TargetHardware`] — a bundle selecting a hardware profile and exposing the
//!   above, so the rest of the stack is platform-agnostic.
//!
//! All backends are selected at runtime; the default [`SimHardware`] runs
//! entirely in-memory and is what CI and the bench simulator exercise.

use std::collections::BTreeMap;

/// A discrete breaker coil / status contact driven over GPIO.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Coil {
    /// Trip coil (energize to open the breaker).
    Trip,
    /// Close coil (energize to close the breaker).
    Close,
    /// Auxiliary status contact (breaker open/closed feedback).
    Status,
}

/// Result of an I/O operation against hardware.
pub type IoResult<T> = std::result::Result<T, IoError>;

/// Hardware I/O failure (no `unsafe`, no panic paths on the control path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoError(pub String);

impl std::fmt::Display for IoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hardware I/O error: {}", self.0)
    }
}

impl std::error::Error for IoError {}

/// GPIO / relay control surface. Implemented by real hardware and by
/// [`SimHardware`].
pub trait RelayInterface {
    /// Energize (`true`) or de-energize (`false`) a coil. MUST NOT physically
    /// actuate live equipment in any backend used for simulation/HIL bring-up.
    fn set_coil(&mut self, breaker: &str, coil: Coil, energized: bool) -> IoResult<()>;
    /// Read a status contact.
    fn read_status(&self, breaker: &str) -> IoResult<bool>;
}

/// Serial I/O driver (RS-232/RS-485) for legacy DNP3/Modbus links.
pub trait SerialPort {
    /// Write raw bytes to the port.
    fn write(&mut self, frame: &[u8]) -> IoResult<usize>;
    /// Read up to `buf.len()` bytes (non-blocking best-effort in sim).
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize>;
}

/// Ethernet I/O driver (socket) for IEC 61850 / DNP3-IP.
pub trait EthernetLink {
    /// Send a datagram / stream segment.
    fn send(&mut self, frame: &[u8]) -> IoResult<usize>;
    /// Receive into `buf`.
    fn recv(&mut self, buf: &mut [u8]) -> IoResult<usize>;
}

/// A complete hardware target: a relay interface plus transports.
pub trait TargetHardware: RelayInterface + Send {
    /// Human-readable profile name (e.g. "raspberry-pi", "sim").
    fn profile(&self) -> &str;
    /// Build the serial port for the given unit id (sim returns an in-memory one).
    fn serial(&mut self, unit: u8) -> Box<dyn SerialPort>;
    /// Build the Ethernet link for the given VLAN/service (sim returns in-memory).
    fn ethernet(&mut self, service: &str) -> Box<dyn EthernetLink>;
}

/// In-memory hardware backend used by simulation, CI, and the bench rig.
#[derive(Debug, Clone, Default)]
pub struct SimHardware {
    /// Per-breaker coil states (energized = true).
    coils: BTreeMap<String, BTreeMap<Coil, bool>>,
    /// Per-breaker last-known status contact.
    status: BTreeMap<String, bool>,
}

impl SimHardware {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reflect a coil action into the simulated status contact (trip opens,
    /// close closes). This is the *dummy* breaker model — no real device.
    pub fn apply_breaker_physics(&mut self, breaker: &str) {
        let trip = self
            .coils
            .get(breaker)
            .and_then(|c| c.get(&Coil::Trip).copied())
            .unwrap_or(false);
        let close = self
            .coils
            .get(breaker)
            .and_then(|c| c.get(&Coil::Close).copied())
            .unwrap_or(false);
        let closed = !trip && close;
        self.status.insert(breaker.to_string(), closed);
    }
}

impl RelayInterface for SimHardware {
    fn set_coil(&mut self, breaker: &str, coil: Coil, energized: bool) -> IoResult<()> {
        self.coils
            .entry(breaker.to_string())
            .or_default()
            .insert(coil, energized);
        self.apply_breaker_physics(breaker);
        Ok(())
    }

    fn read_status(&self, breaker: &str) -> IoResult<bool> {
        Ok(*self.status.get(breaker).unwrap_or(&false))
    }
}

impl TargetHardware for SimHardware {
    fn profile(&self) -> &str {
        "sim"
    }
    fn serial(&mut self, _unit: u8) -> Box<dyn SerialPort> {
        Box::new(InMemoryPipe::default())
    }
    fn ethernet(&mut self, _service: &str) -> Box<dyn EthernetLink> {
        Box::new(InMemoryPipe::default())
    }
}

/// A loopback in-memory pipe standing in for a serial/Ethernet link in sim.
#[derive(Debug, Default)]
pub struct InMemoryPipe {
    tx: Vec<u8>,
    rx: Vec<u8>,
}

impl SerialPort for InMemoryPipe {
    fn write(&mut self, frame: &[u8]) -> IoResult<usize> {
        self.tx.extend_from_slice(frame);
        // Loop back so a reader sees what was written (deterministic HIL test).
        self.rx.extend_from_slice(frame);
        Ok(frame.len())
    }
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        let n = self.rx.len().min(buf.len());
        buf[..n].copy_from_slice(&self.rx[..n]);
        self.rx.drain(..n);
        Ok(n)
    }
}

impl EthernetLink for InMemoryPipe {
    fn send(&mut self, frame: &[u8]) -> IoResult<usize> {
        self.tx.extend_from_slice(frame);
        self.rx.extend_from_slice(frame);
        Ok(frame.len())
    }
    fn recv(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        let n = self.rx.len().min(buf.len());
        buf[..n].copy_from_slice(&self.rx[..n]);
        self.rx.drain(..n);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_coil_trip_opens_breaker() {
        let mut hw = SimHardware::new();
        hw.set_coil("BRK1", Coil::Close, true).unwrap();
        assert!(hw.read_status("BRK1").unwrap());
        hw.set_coil("BRK1", Coil::Trip, true).unwrap();
        assert!(!hw.read_status("BRK1").unwrap());
    }

    #[test]
    fn pipe_loopback_roundtrip() {
        let mut pipe = InMemoryPipe::default();
        let n = pipe.write(&[0x05, 0x64, 0xC4]).unwrap();
        assert_eq!(n, 3);
        let mut buf = [0u8; 3];
        let m = pipe.read(&mut buf).unwrap();
        assert_eq!(m, 3);
        assert_eq!(buf, [0x05, 0x64, 0xC4]);
    }
}
