# Inspect the evidence

[Open the quality dashboard](../../quality/index.html) · [Compare scope](comparison.html) · [Read the changes](changes.html)

## Why a suite can fail at 99.99%

The original delivery recorded three exhaustive matrices of 4,096 cases each. The 15 remaining system and contract checks exercised different failure modes. A socket failure in this small group blocked a green result for the entire run.

| Original suite | Passed | Failed | What it exercised |
|---|---:|---:|---|
| Suite roll-ups | 4,096 | 0 | Outcome combinations |
| Coverage unions | 4,096 | 0 | Overlapping hit sets |
| Regression deltas | 4,096 | 0 | Baseline and current pairs |
| System and contracts | 14 | 1 | End-to-end and library behavior |
| **All checks** | **12,302** | **1** | **Original gate failed** |

The archived coverage report counted 910 of 948 lines and 142 of 154 branches. Its measurement boundary included generated contract code and build automation. Only compare percentages measured on equivalent source sets.

## From work item to evidence

```mermaid
flowchart TD
  Story["Product risk"] --> Case["Expected result"]
  Case --> Red["Reproduce failure"]
  Red --> Green["Implement fix"]
  Green --> Review["Review and refactor"]
  Review --> Suites["Run dependent suites"]
  Suites --> Decision{"Evidence complete?"}
  Decision -->|No| Red
  Decision -->|Yes| Candidate["Ready for owner review"]
```

Each level owns its own result. The team can reopen the narrowest failing item and rerun its ancestors. Promotion requires a separate decision.

[Read the delivery matrix](pipeline.html) · [Download the engineering feedback (PDF)](../../files/engineering-review.pdf)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
