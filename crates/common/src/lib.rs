// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Shared primitives for the TPT Relay protocol and control stack.
//!
//! `tpt-relay-common` provides cross-crate types used by every protocol
//! implementation: physical measurement values, quality flags, timestamps,
//! network byte buffers, and a memory-safe error model. Keeping these in one
//! crate avoids duplicated, divergent definitions across IEC 61850 / DNP3 /
//! Modbus implementations.

pub mod audit;
pub mod error;
pub mod measurement;
pub mod time;
pub mod transport;

pub use audit::{AuditCategory, AuditEvent, AuditLog};
pub use error::{Error, Result};
pub use measurement::{Measurement, Quality, Value};
pub use time::Timestamp;
pub use transport::ByteBuf;
