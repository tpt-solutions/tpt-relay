// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Native DNP3 protocol support.
//!
//! DNP3 (Distributed Network Protocol) is the dominant SCADA protocol for
//! utility communications in North America. This crate models the link-layer
//! frame and the application-layer fragments (requests/responses) with the
//! object groups needed for utility comms: binary inputs, analog inputs,
//! binary outputs (control), and their event variants.
//!
//! Both an **outstation** (field device) side and a **master** (control center)
//! side are modeled as state machines over the same wire types.

pub mod app;
pub mod link;
pub mod object;

pub use app::{AppFragment, AppFunction, AppRequest, AppResponse};
pub use link::{LinkFrame, LinkFunction};
pub use object::{AnalogInput, BinaryInput, ObjectHeader, ObjectValue};
