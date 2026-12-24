> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Pilot the next release
Choose a team with repeated manual reconciliation or several test runners. Give the release owner responsibility for the approved inventory. Give engineering responsibility for correcting evidence gaps.

## Run a short pilot
1. Record the test IDs that must be present. Include a one-case suite and at least one nested suite.
2. Import a normal run and check it against the existing report.
3. Remove one observation deliberately. Confirm that it appears by name and blocks qualification.
4. Repeat one previously failing case. Confirm that the original failure remains visible.
5. Compare review time, missed tests and false approvals against the current process.

## What to measure
Track elapsed review time, missing results found before promotion, repeated investigations and the proportion of releases with complete evidence. Establish a baseline before estimating savings.

## Current limits
This is a local engineering candidate. The Linux runner and stream interface can be evaluated independently. Container execution, independent reconstruction and production licensing still require review. No hosted deployment is included.
