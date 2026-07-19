// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! MQTT-over-cellular interface contract to `tpt-power-utility`.
//!
//! **Phase 3 stub.** `tpt-power-utility` is an external repo that is not yet
//! available, so the *other side* of this contract is mocked. This module
//! defines the message shapes the relay will publish to the utility (grid state,
//! alarms, trip events) and a `MockCellularLink` that records what would have
//! been sent over MQTT. The real broker connection (TLS + cellular) is filled
//! in once the external contract is finalized.
//!
//! Nothing here touches live equipment — it is simulation/contract scaffolding.

use serde::{Deserialize, Serialize};
use tpt_relay_common::time::Timestamp;

/// Grid-state snapshot published to the utility at a slow cadence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GridStateReport {
    pub substation: String,
    pub at: Timestamp,
    pub frequency_hz: f64,
    pub total_generation_mw: f64,
    pub total_load_mw: f64,
    pub energized_buses: u32,
}

/// A protection trip / alarm event published immediately.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProtectionEvent {
    pub at: Timestamp,
    pub element: String,
    pub tripped: bool,
    pub detail: String,
}

/// Messages the relay sends to `tpt-power-utility` over MQTT.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum UplinkMessage {
    GridState(GridStateReport),
    Protection(ProtectionEvent),
}

/// A mock cellular/MQTT transport used until the real broker contract exists.
///
/// It validates *what would be sent* (serialization + topic routing) without
/// performing any network I/O, and is safe to use in simulation and CI.
#[derive(Debug, Default)]
pub struct MockCellularLink {
    published: Vec<(String, String)>,
}

impl MockCellularLink {
    /// Topic for a given message kind (mirrors the intended broker topics).
    pub fn topic(msg: &UplinkMessage) -> String {
        match msg {
            UplinkMessage::GridState(_) => "tpt/relay/grid_state".to_string(),
            UplinkMessage::Protection(_) => "tpt/relay/protection".to_string(),
        }
    }

    /// "Publish" a message: serialize it and record the (topic, payload).
    ///
    /// # Errors
    /// Returns a string error if serialization fails.
    pub fn publish(&mut self, msg: &UplinkMessage) -> std::result::Result<(), String> {
        let payload = serde_json::to_string(msg).map_err(|e| e.to_string())?;
        self.published.push((Self::topic(msg), payload));
        Ok(())
    }

    /// All messages recorded since construction.
    pub fn sent(&self) -> &[(String, String)] {
        &self.published
    }
}
