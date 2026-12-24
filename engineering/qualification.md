> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Test design and qualification
Every test group is a suite. A suite contains cases, child suites, or both. Inventory rejects empty groups, duplicate group IDs, duplicate case IDs and nesting beyond 48. Unique case IDs prevent double counting. A root can contain one case. External tests need only stable IDs.

```mermaid
classDiagram
    Suite "1" *-- "0..*" Suite : contains
    Suite "1" *-- "0..*" Case
    Case "1" --> "0..*" Observation
    Observation --> Status
    Suite --> Report
    Report "1" *-- "0..*" Report
    class Case {
        string id
        string[] argv
        int exit
        string contains
        int timeout_ms
    }
    class Observation {
        string id
        string status
        int exit
        int ms
        string output
    }
```

## Recursive evaluation
Index observations by case ID. Count the first outcome once. Include every attempt in work time. Repeated IDs block acceptance even if they pass. Divergent outcomes also identify flakiness. Unexpected IDs block the root. Children fold bottom up. Work time is additive and can exceed elapsed wall time.

```mermaid
flowchart TD
    Plan --> Inventory
    Inventory --> Child["Resolve child suites"]
    Child --> Case["Match attempts by ID"]
    Case --> Sum["Fold counts and exceptions"]
    Sum --> Parent{"Another parent?"}
    Parent -->|Yes| Sum
    Parent -->|No| Gate{"Complete and passing?"}
    Gate -->|No| Hold
    Gate -->|Yes| Eligible
```

## Verification vectors
- Six case leaves use every combination of pass, fail, skip and absent. The 4096 vectors check individual category counts and the all-pass gate. Only vector zero qualifies.
- For each of 64 baseline masks and 64 current masks compare six test outcomes. Regressions equal old AND NOT new. Fixes equal new AND NOT old.
- Independently merge each pair of six-bit LCOV masks. Line and branch coverage equal the population count of their union. Never average child percentages. Only combine matching source revisions and coordinate conventions.
- A synthetic reproduction of the BATS discrepancy expects 416 cases, receives 310 and must identify 106 missing. The test passes only if the simulated run is rejected.
- A separate control character fixture documents the failing assertion and subsequent correction. Build failures are recorded separately.
- Tests exercise NDJSON replay, TAP plans, XML imports, SQLite baseline conflicts, Unix stream equivalence and process isolation. A blocked environment test remains visible.

## Quality gates
Require more than 90 percent line and branch coverage with 100 percent as the target. Run formatting, Clippy with denied warnings, all suite levels and browser checks. Evaluate missing and failing checks independently. A complete reconstruction assessment is deferred until both sites have explicit approval. Hold the GitHub push and 0.0.1 tag until separately authorized.
