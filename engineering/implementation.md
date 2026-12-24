> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Implementation and integration
The hanaden-utcrs facade imports the model, schema, inventory, suite, execution, listener, adapter, evidence, coverage, regression, storage, reporting and relay providers. API packages own the contracts. A local path dependency on projects/sdk is sufficient. External consumers use the same reporting module and CLI as this build.

## Rust publication
```rust
use hanaden_utcrs::reporting::{Publication, Publisher};
let kit = Publication {
    suite: &suite, observations: &results,
    baseline: &prior, metrics: &coverage,
    context: serde_json::json!({"title":"My service"})
};
kit.publish(std::path::Path::new("out"))?;
```
Use an empty baseline for initial discovery. Later supply observations from a comparable run. Match suite and observation identifiers exactly. The exporter escapes report data embedded into HTML and sanitizes Markdown. Keep project metadata trusted and review raw output before sharing.

## Compatibility
The envelope validator checks version, Zulu timestamp, run ID, event identity, payload object and conditional test ID. Native replay also requires the starting suite, closing count and paired test outcomes. Archived 1.0.0 records can be validated and imported without claiming native replay compatibility. XML adapters consume JUnit, TRX and line hits from Cobertura and JaCoCo. Branch identity is preserved from LCOV. No inferred branch counts from XML aggregates. SARIF findings stay distinct from test results.

## Storage and diagnostics
The run table stores original NDJSON and SHA-256. Repeated identical insertion is idempotent. A conflicting payload or a digest mismatch fails. A baseline name is write-once. Keep an external copy of each stream. Hashes detect accidental changes and do not authenticate a malicious writer. Enable UTCRS_TRACE=1 for JSON tracing to stderr. Events consult the current OpenTelemetry context. No remote collector is required.

## Build model
Rust 1.92.0 produces the release executable. A separate pinned nightly runs the two Rust Zscript case generators and instruments branch coverage. The test matrix sources remain in the workspace for offline stable builds. The schema build script compiles the executable architecture. The build does not require a prior UTCRS binary. Cargo metadata generates the package table. The report consumes the native runner output with a separately enumerated inventory.
