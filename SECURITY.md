# Security Policy

## Supported Versions

TPT Relay is pre-1.0 and under active development. Only the latest `main` branch
is supported. Do not deploy to production until Phase 4 (NERC CIP certification)
is complete.

## ⚠️ Live-Equipment Guardrail

This software must **not** be connected to live grid equipment, real breakers, or
production substations until NERC CIP certification and an independent
third-party safety review have both passed. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Reporting a Vulnerability

Report security vulnerabilities privately to **security@tptsolutions.example**
(mailbox to be provisioned). Do **not** open a public issue for security defects.

Include:

- A description of the vulnerability and its impact.
- Steps to reproduce or a proof of concept.
- Affected version/commit.

We aim to acknowledge within 5 business days and provide a remediation timeline
within 30 days.

## Supply-Chain Review

Part of NERC CIP readiness is a defensible software supply chain:

- **SBOM** — an SBOM is generated from `cargo metadata` / `cargo CycloneDX` and
  archived with each release.
- **`cargo audit`** — run on every CI build; RUSTSEC advisories fail the build.
- **Vendoring** — for certified builds, dependencies are vendored
  (`cargo vendor`) and the vendor hash is pinned so builds are reproducible and
  offline-capable.
- **License compatibility** — every dependency must be permissively licensed
  (MIT/Apache-2.0/BSD/ISC/Zlib or compatible). Copyleft (GPL/LGPL/AGPL)
  dependencies are not accepted without an explicit exception.

## Audit Trail / Logging

Phases 1–2 log protection decisions and control actions with monotonically
ordered, simulation-time-stamped records (`tpt_relay_common::Timestamp`). A
tamper-evident audit trail format is specified in Phase 4 documentation.
