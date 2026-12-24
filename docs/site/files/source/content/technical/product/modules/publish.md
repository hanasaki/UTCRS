# Reporting API

{{flow}}

The reporting library joins suite outcomes, baseline deltas and coverage. Its publisher produces report.json, junit.xml and an offline HTML view. Consumers can use the library without starting a service.

## Consumer guidance

Use the report JSON for inventory checks. XML export is built from supplied observations, so a missing planned test may have no XML result. Keep both artifacts with the reviewed plan.

[Examine verification cases](../../delivery/modules/publish.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
