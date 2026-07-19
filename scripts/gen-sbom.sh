#!/usr/bin/env bash
# Generate an SBOM for TPT Relay (NERC CIP supply-chain readiness).
# Requires: cargo install cargo-cyclonedx
set -euo pipefail
cd "$(dirname "$0")/.."
cargo cyclonedx --all --format xml --output-file sbom.xml
echo "SBOM written to sbom.xml"
