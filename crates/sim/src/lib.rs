// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Simulation harness and grid models for TPT Relay.
//!
//! Provides:
//! * **device** — a mock IED/RTU endpoint exposing protocol-independent
//!   measurements and controllable breaker state, so protocol crates and
//!   protection logic are testable in simulation without hardware.
//! * **grid** — a graph model of a substation/feeder topology supporting fault
//!   detection and automatic re-routing (self-healing) over alternate lines.
//! * **harness** — deterministic, fixed-step simulation driver used by the
//!   integration tests and the timing harness.

pub mod bench;
pub mod device;
pub mod grid;
pub mod hardware;
pub mod harness;
pub mod mqtt_cell;
pub mod state_estimation;

pub use bench::{BenchReport, BenchRig, TRIP_BUDGET};
pub use device::{BreakerState, MockIed};
pub use grid::{EdgeId, Grid, NodeId, NodeType};
pub use hardware::{Coil, RelayInterface, SimHardware, TargetHardware};
pub use harness::SimHarness;
pub use mqtt_cell::{GridStateReport, MockCellularLink, ProtectionEvent, UplinkMessage};
pub use state_estimation::{EstimatorConfig, FlowMeasurement, PowerModel, StateEstimate};
