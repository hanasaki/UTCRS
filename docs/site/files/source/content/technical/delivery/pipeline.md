# Product engineering matrix

A product can be a single API, a reusable library or the whole system. Each has a consumer and an independently testable outcome. This is the proposed operating model for the broader Praxis process.

| Level | Work item | Deliverable | Exit evidence |
|---|---|---|---|
| Strategy | Reduce hidden release risk | Business decision and owner | Named failure scenario |
| Driver | Account for required tests | Coverage obligation | Reviewed inventory |
| Motivation | Detect silent omissions | Measurable acceptance rule | One absent case blocks promotion |
| Architecture | Separate plan and observations | Stable input contracts | Consumer compiles and reads both inputs |
| Feature | Report missing IDs | API and CLI behavior | Consistent outcome across entry points |
| Specification | Require A and B, observe only A | Executable fixture | B alone is missing |
| Test | Restore B and rerun | Paired regression cases | Both positive and negative controls pass |
| Packaging | Install the artifact | Versioned distribution | Clean consumer reproduces the result |
| Operations | Review regressions | Retained evidence and decision | Owner accepts or opens corrective work |

## Keep the loop small

A Kanban card links the requirement, owner, failing example, implementation and proof. A blocked child remains visible in its parent. A developer writes a failing test before implementation, confirms the repair and refactors under regression checks. A changed contract reopens dependent cards.

Examples of verification work by stage follow in [collect](modules/collect.html), [analyze](modules/analyze.html) and [publish](modules/publish.html).

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
