> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Can you account for every test?
A green build can hide tests that never ran. Hanaden UTCRS gives a release reviewer the expected inventory, the results that arrived and the cases still missing. The decision stays with the team.

## The cost of an invisible gap
In a historical Bash project, the runner reported 310 passing tests against an inventory of 416. A reviewer looking only at the reported results would have seen a perfect pass rate. The actual inventory was only 74.52% complete.

The UTCRS regression fixture reconstructs that discrepancy. It names the 106 missing cases and withholds a passing result. This gives the team a specific recovery task before the release proceeds.

## One report for three decisions
- A product owner can see whether every required check ran and what still needs attention.
- An engineering lead can inspect nested suite results, changed outcomes and uncovered source.
- A delivery team can archive the same report as JSON, JUnit and a local website for later review.

## Where it fits
Start with a single release-critical workflow. Keep the existing runner, capture a known inventory and compare each execution against it. Use the results to decide whether a wider rollout is justified.
