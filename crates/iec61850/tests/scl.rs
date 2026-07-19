// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Tests for SCL/ICD parsing using a minimal but realistic ICD fragment.

use tpt_relay_iec61850::Icd;

const ICD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SCL xmlns="http://www.iec61850.org/nsd" version="2007B">
  <Substation name="SUB-A" desc="Demo"/>
  <IED name="IED1" manufacturer="TPT" type="REL-1">
    <AccessPoint name="S1">
      <Server>
        <LDevice inst="LD0">
          <LN lnClass="LLN0" inst="" />
          <LN lnClass="PTOC" inst="1">
            <DOI name="Str">
              <DAI name="setTm"><Val>200</Val></DAI>
            </DOI>
            <DOI name="Op">
              <DAI name="t"><Val>0</Val></DAI>
            </DOI>
          </LN>
          <LN lnClass="MMXU" inst="1">
            <DOI name="Amp">
              <DAI name="mag"><Val>0.0</Val></DAI>
            </DOI>
          </LN>
        </LDevice>
      </Server>
    </AccessPoint>
  </IED>
</SCL>"#;

#[test]
fn parses_ied_and_logical_nodes() {
    let icd = Icd::parse(ICD).unwrap();
    assert_eq!(icd.substation_name.as_deref(), Some("SUB-A"));
    assert_eq!(icd.ieds.len(), 1);
    let ied = &icd.ieds[0];
    assert_eq!(ied.name, "IED1");
    assert_eq!(ied.manufacturer.as_deref(), Some("TPT"));
    assert_eq!(ied.logical_devices.len(), 1);
    let ld = &ied.logical_devices[0];
    assert_eq!(ld.inst, "LD0");
    assert_eq!(ld.logical_nodes.len(), 3);
    let ptoc = ld
        .logical_nodes
        .iter()
        .find(|n| n.ln_class == "PTOC")
        .unwrap();
    assert_eq!(
        ptoc.data_objects
            .get("Str")
            .unwrap()
            .attributes
            .get("setTm")
            .unwrap(),
        "200"
    );
}

#[test]
fn rejects_document_without_ied() {
    let junk = "<SCL><Substation name=\"X\"/></SCL>";
    assert!(Icd::parse(junk).is_err());
}
