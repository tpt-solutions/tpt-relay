// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! SCL / ICD configuration parsing for IEC 61850.
//!
//! Substation Configuration description Language (SCL) is the XML exchange
//! format for IED capabilities (ICD files) and system configurations (SCD).
//! This module extracts the configuration tree that the relay actually needs:
//! the IEDs, their logical devices, logical nodes, and the data objects that
//! map to physical inputs and GOOSE control blocks.
//!
//! The parser is strict about required structure but tolerant of unknown
//! vendor extensions: unrecognized elements are skipped rather than failing, so
//! a real-world ICD does not break the loader. Namespace prefixes are stripped.

use std::collections::BTreeMap;
use tpt_relay_common::error::{Error, Result};

/// A parsed ICD/SCL document, scoped to relay-relevant content.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Icd {
    /// Substation/configuration name (from `Substation`).
    pub substation_name: Option<String>,
    /// IEDs described in the document.
    pub ieds: Vec<Ied>,
}

/// An Intelligent Electronic Device (the physical relay/RTU).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ied {
    pub name: String,
    pub manufacturer: Option<String>,
    pub type_name: Option<String>,
    pub logical_devices: Vec<LogicalDevice>,
}

/// A logical device grouping logical nodes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LogicalDevice {
    pub inst: String,
    pub logical_nodes: Vec<LogicalNode>,
}

/// A logical node (e.g. `PTOC` overcurrent, `MMXU` measurements).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LogicalNode {
    pub ln_class: String,
    pub inst: String,
    /// Data objects keyed by name; each maps to typed data attributes.
    pub data_objects: BTreeMap<String, DataObject>,
}

/// A data object with its attribute values.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataObject {
    pub attributes: BTreeMap<String, String>,
}

impl Icd {
    /// Parse an SCL document from a UTF-8 string.
    ///
    /// # Errors
    /// Returns [`Error::Validation`] when the document has no IED element.
    pub fn parse(xml: &str) -> Result<Self> {
        let mut reader = quick_xml::Reader::from_str(xml);
        reader.config_mut().trim_text(true);

        let mut state = ParseState::default();
        let mut buf = Vec::new();

        loop {
            buf.clear();
            use quick_xml::events::Event;
            match reader.read_event_into(&mut buf) {
                Ok(Event::Eof) => break,
                Ok(Event::Start(e)) => {
                    let name = local_name(e.name().as_ref());
                    state.on_start(&name, e.attributes());
                }
                Ok(Event::Empty(e)) => {
                    // Self-closing element: process as start then end.
                    let name = local_name(e.name().as_ref());
                    let attrs = e.attributes();
                    state.on_start(&name, attrs);
                    state.on_end(&name);
                }
                Ok(Event::End(e)) => {
                    let name = local_name(e.name().as_ref());
                    state.on_end(&name);
                }
                Ok(Event::Text(t)) => {
                    if let Ok(raw) = std::str::from_utf8(t.as_ref()) {
                        state.on_text(raw);
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    return Err(Error::Validation(format!(
                        "XML parse error at position {}: {e}",
                        reader.buffer_position()
                    )));
                }
            }
        }

        state.icd.substation_name = state.substation_name.take();
        if state.icd.ieds.is_empty() {
            return Err(Error::Validation("no IED element found in SCL".into()));
        }
        Ok(state.icd)
    }

    /// Find the first IED by name.
    pub fn ied_by_name(&self, name: &str) -> Option<&Ied> {
        self.ieds.iter().find(|i| i.name == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValCtx {
    Dai,
    Doi,
    None,
}

/// Mutable accumulator for the SCL/ICD streaming parser.
#[derive(Debug, Default)]
struct ParseState {
    icd: Icd,
    substation_name: Option<String>,
    ied: Option<Ied>,
    ln: Option<LogicalNode>,
    doi_name: Option<String>,
    dai_name: Option<String>,
    val_ctx: Option<ValCtx>,
}

impl ParseState {
    fn on_start<'a>(&mut self, name: &str, attrs: quick_xml::events::attributes::Attributes<'a>) {
        match name {
            "Substation" => self.substation_name = attr(&attrs, "name"),
            "IED" => {
                self.ied = Some(Ied {
                    name: attr(&attrs, "name").unwrap_or_else(|| "<unnamed>".into()),
                    manufacturer: attr(&attrs, "manufacturer"),
                    type_name: attr(&attrs, "type"),
                    logical_devices: Vec::new(),
                });
            }
            "LDevice" => {
                let inst = attr(&attrs, "inst").unwrap_or_default();
                if let Some(ied) = self.ied.as_mut() {
                    ied.logical_devices.push(LogicalDevice {
                        inst,
                        logical_nodes: Vec::new(),
                    });
                }
            }
            "LN" | "LN0" => {
                self.ln = Some(LogicalNode {
                    ln_class: attr(&attrs, "lnClass").unwrap_or_default(),
                    inst: attr(&attrs, "inst").unwrap_or_default(),
                    data_objects: BTreeMap::new(),
                });
            }
            "DOI" => self.doi_name = attr(&attrs, "name"),
            "DAI" => self.dai_name = attr(&attrs, "name"),
            "Val" => {
                self.val_ctx = Some(if self.dai_name.is_some() {
                    ValCtx::Dai
                } else if self.doi_name.is_some() {
                    ValCtx::Doi
                } else {
                    ValCtx::None
                });
            }
            _ => {}
        }
    }

    fn on_end(&mut self, name: &str) {
        match name {
            "IED" => {
                if let Some(mut i) = self.ied.take() {
                    if let Some(ld) = i.logical_devices.last_mut() {
                        if let Some(n) = self.ln.take() {
                            ld.logical_nodes.push(n);
                        }
                    }
                    self.icd.ieds.push(i);
                }
                self.ln = None;
            }
            "LDevice" => {
                if let Some(ied) = self.ied.as_mut() {
                    if let Some(ld) = ied.logical_devices.last_mut() {
                        if let Some(n) = self.ln.take() {
                            ld.logical_nodes.push(n);
                        }
                    }
                }
            }
            "LN" | "LN0" => {
                if let Some(n) = self.ln.take() {
                    if let Some(ied) = self.ied.as_mut() {
                        if let Some(ld) = ied.logical_devices.last_mut() {
                            ld.logical_nodes.push(n);
                        }
                    }
                }
            }
            "DOI" => self.doi_name = None,
            "DAI" => self.dai_name = None,
            "Val" => self.val_ctx = None,
            _ => {}
        }
    }

    fn on_text(&mut self, text: &str) {
        if self.val_ctx.is_none() {
            return;
        }
        let value = text.to_string();
        match self.val_ctx {
            Some(ValCtx::Dai) => {
                if let (Some(ln), Some(doi), Some(dai)) =
                    (&mut self.ln, &self.doi_name, &self.dai_name)
                {
                    ln.data_objects
                        .entry(doi.clone())
                        .or_default()
                        .attributes
                        .insert(dai.clone(), value);
                }
            }
            Some(ValCtx::Doi) => {
                if let (Some(ln), Some(doi)) = (&mut self.ln, &self.doi_name) {
                    ln.data_objects
                        .entry(doi.clone())
                        .or_default()
                        .attributes
                        .insert("Val".into(), value);
                }
            }
            Some(ValCtx::None) | None => {}
        }
    }
}

fn local_name(q: &[u8]) -> String {
    match q.iter().rposition(|&b| b == b':') {
        Some(p) => String::from_utf8_lossy(&q[p + 1..]).into_owned(),
        None => String::from_utf8_lossy(q).into_owned(),
    }
}

fn attr(attrs: &quick_xml::events::attributes::Attributes<'_>, key: &str) -> Option<String> {
    for a in attrs.clone().flatten() {
        if local_name(a.key.as_ref()) == key {
            return Some(String::from_utf8_lossy(a.value.as_ref()).into_owned());
        }
    }
    None
}
