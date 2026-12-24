# Consume only the libraries you need

The original workspace had 29 packages. Thirteen API and implementation pairs accounted for 26. The SDK, CLI and build task supplied the other three. Registry publication remains disabled.

## Choose an entry point

| Consumer | Package | Responsibility |
|---|---|---|
| Report generator | `hanaden-utcrs-reporting` | Compute a report and emit HTML, JSON or JUnit |
| Coverage tool | `hanaden-utcrs-coverage` | Parse coverage records and derive summaries |
| Comparison tool | `hanaden-utcrs-regression` | Compare observations across runs |
| Embedded application | `hanaden-utcrs` | Access the domain libraries through the SDK |
| Shell automation | `hanaden-utcrs-cli` | Install the `hanaden-utcrs` executable |

## Dependency boundary

The original report generator depended on six pairs of first-party crates. This includes the reporting pair itself. Their combined **450 Rust lines** are part of the original 1,201, so reusing them earns no automatic savings credit.

```mermaid
flowchart TD
  Consumer["Independent Rust consumer"] --> Reporting
  SDK["SDK facade"] --> Reporting
  Reporting --> Inventory
  Reporting --> Suite
  Reporting --> Coverage
  Reporting --> Regression
  Suite --> Model
  Inventory --> Model
```

The diagram groups API and implementation pairs. A direct reporting consumer should have no dependency on the CLI, execution sandbox or server. Inspect the resolved dependency graph in the consuming project to check that boundary.

[Collection](modules/collect.html) · [Analysis](modules/analyze.html) · [Publication](modules/publish.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
