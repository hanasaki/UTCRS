# Human direction in AI-assisted engineering

Frederick Bloom led the architecture review. He asked the AI to defend its estimates against the delivered source and to identify what another product could consume. Three interventions changed the engineering plan.

| AI proposal | Bloom’s challenge | Decision |
|---|---|---|
| Compare total project lines | Separate runtime, tests, automation and new scope | Use 1,201 original Rust runtime lines as the starting point |
| Plan a reporting framework | Which reusable crates already exist? | Test direct use of the existing reporting library before extracting another framework |
| Describe persistent service as new | What did the original executable already do? | Count the foreground service as retained behavior |

## Why the accounting mattered

The proposal appeared to shrink the original CLI from 267 to 160 lines. Yet 64 of those 107 lines moved to the SDK and runtime. The other 43 covered responsibilities whose replacement still needed evaluation. The smaller CLI alone proved no system-wide savings.

The collaboration used OpenAI Codex. The historical record does not establish an exact model identifier for each proposal, person-hours lost or dollars saved. Those quantities remain unreported.

[Review the comparison method](../../technical/delivery/comparison.html) · [Download the process review (PDF)](../../files/engineering-review.pdf)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
