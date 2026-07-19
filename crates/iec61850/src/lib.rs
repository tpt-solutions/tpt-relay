// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Native IEC 61850 protocol support.
//!
//! This crate currently provides:
//! * **SCL/ICD parsing** — reads the `IED`/`LN`/`DOI`/`DAI` structure from an
//!   SCL (Substation Configuration description Language) XML document using a
//!   streaming, allocation-bounded parser. Only the elements needed for relay
//!   configuration are modeled; the full schema is intentionally out of scope.
//! * **GOOSE** — the Generic Object Oriented Substation Event publish/subscribe
//!   message model and (de)serialization for fast station-bus event delivery.
//! * **MMS** — the client/server (TCP) companion: association management plus
//!   confirmed `Read`/`Write` of named IED variables, with a minimal in-process
//!   [`MmsServer`] for simulation and bench testing.
//!
//! Conformance against the full IEC 61850-8-1 specification is tracked in the
//! crate docs and the project ADRs; see `docs/adr/`.

pub mod goose;
pub mod mms;
pub mod scl;

pub use goose::{GooseEntry, GooseMessage, GooseState, GooseValue};
pub use mms::{
    MmsPdu, MmsPduKind, MmsRequest, MmsResponse, MmsServer, MmsValue, MMS_MAX_PDU, MMS_TCP_PORT,
    TPKT_HEADER_LEN,
};
pub use scl::{Icd, Ied, LogicalDevice, LogicalNode};
