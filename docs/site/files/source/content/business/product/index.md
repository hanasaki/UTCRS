# When every reported test passes

A Bash runner returned **310 passes and no failures**. The test plan called for **416 checks**. No failing result announced the missing work. Frederick Bloom used that gap to frame a different release question. Did every required test actually run?

| View | Result | Decision |
|---|---|---|
| Runner | 310 of 310 reported passes | Investigate inventory before promotion |
| Plan | 310 of 416 required cases observed | 74.52% accounted for |
| **UTCRS replay** | **106 missing IDs** | Hold the release and recover the missing cases |

This example is a regression fixture based on an earlier project. [UTCRS’s own test results](../../quality/index.html) are a separate run.

## How it works

UTCRS brings test results and coverage together. A team keeps its existing runner and supplies a reviewed list of expected checks. UTCRS groups observations into suites, flags discrepancies and generates reports for people and build systems.

[Collect results](modules/collect.html) · [Analyze a run](modules/analyze.html) · [Share evidence](modules/publish.html)

## Try it on one decision

Choose a release-critical feature. Freeze its test list before execution. Remove one result deliberately and check that the report names it. Restore the result and confirm that the same plan passes. This proves the team can detect a silent omission.

[See the two-case demonstration](../../technical/product/index.html) · [Read the release assessment](../delivery/index.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
