// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Real-time control & timing for TPT Relay.
//!
//! Contains:
//! * **LFC** — Load Frequency Control loop keeping grid frequency at nominal.
//! * **AGC** — Automatic Generation Control allocating setpoints across units.
//! * **timing** — a deterministic timing/determinism harness that *measures*
//!   per-sample computation cost so sub-20 ms trip latency can be proven rather
//!   than assumed (see the Phase 2 ADR and the `trip_latency` benchmark).

pub mod agc;
pub mod lfc;
pub mod timing;

pub use agc::{Agc, AgcSettings, AgcUnit};
pub use lfc::{Lfc, LfcSettings};
pub use timing::{Measured, TimingHarness};
