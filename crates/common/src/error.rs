// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Error model for the TPT Relay stack.
//!
//! A single `Error` enum is shared across crates so protocol layers can wrap
//! lower-level failures without leaking implementation details to callers.

use std::fmt;

/// Crate-wide error type. Memory-safe by construction: no raw pointers,
/// no `unsafe`, and no heap-backed backtrace capture that could panic.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Input buffer was shorter than required by the wire format.
    InsufficientBytes { needed: usize, have: usize },
    /// A numeric field overflowed its on-wire representation.
    Overflow { field: &'static str },
    /// A discriminated value was outside the valid range.
    InvalidValue { field: &'static str, value: u64 },
    /// UTF-8 decode failure during string field parsing.
    Utf8(std::str::Utf8Error),
    /// Payload failed a protocol-specific validation rule.
    Validation(String),
    /// Generic, message-only error.
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InsufficientBytes { needed, have } => {
                write!(f, "insufficient bytes: needed {needed}, have {have}")
            }
            Error::Overflow { field } => write!(f, "overflow in field `{field}`"),
            Error::InvalidValue { field, value } => {
                write!(f, "invalid value for `{field}`: {value}")
            }
            Error::Utf8(e) => write!(f, "utf8 error: {e}"),
            Error::Validation(s) => write!(f, "validation error: {s}"),
            Error::Other(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::str::Utf8Error> for Error {
    fn from(e: std::str::Utf8Error) -> Self {
        Error::Utf8(e)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error::Other(s.to_string())
    }
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Other(s)
    }
}
