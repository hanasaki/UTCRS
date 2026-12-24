# Input contracts

{{flow}}

The model describes suites, cases and observations. Inventory discovery maps planned IDs. Format adapters convert runner output into observations. Execution, listener and relay components handle different parts of the event path.

## Consumer guidance

An observation has an ID and a status. Preserve the original input alongside normalized output so an engineer can investigate parser errors. Never derive the required list solely from observed IDs.

[Examine verification cases](../../delivery/modules/collect.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
