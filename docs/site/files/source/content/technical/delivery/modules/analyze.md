# Test aggregation

{{flow}}

Use one suite nested inside another. Give the child one failing case and the parent one passing case. Expect two planned cases, one failure and a negative parent gate.

## Additional controls

For coverage, supply overlapping records and assert that one source line contributes once. For regression, switch a passing case to failing and verify its ID in the change set.

[Inspect recorded results](../../../quality/index.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
