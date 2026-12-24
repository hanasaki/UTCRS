# Compare equivalent work

[Current results and comparisons](../../quality/index.html) · [Decision history](changes.html)

## Establish the original denominator

The archived workspace was measured by physical lines, including comments and blanks. Count application code even when it moves into a shared first-party library. Keep generated test output, build automation and documentation in their own categories.

| Original category | Lines | Why it matters |
|---|---:|---|
| Domain libraries | 921 | 149 API and 772 implementation lines |
| SDK | 13 | Public module exports |
| CLI and service | 267 | Executable behavior |
| **Production Rust** | **1,201** | **Runtime subtotal** |
| Browser viewer | 45 | User-facing runtime |
| **Application** | **1,246** | **Runtime across languages** |
| Maintained tests | 442 | Verification code |
| Engineering automation | 178 | Generation and build controls |
| **Maintained executable** | **1,866** | **All three roles** |
| Configuration and deployment | 436 | Build and runtime definitions |
| Documentation | 334 | Human guidance |
| Reference data | 889 | Schemas and examples |
| **Maintained project** | **3,525** | **Excludes generated output** |
| Generated tests | 49,216 | Derived from maintained generators |
| **Inventory** | **52,741** | **Excludes dependency lockfile and third-party assets** |

## Reporting implementation · measured change

The original implementation built multiple snapshots when preparing its outputs. The revised path reuses a single snapshot. Rust implementation lines fell from 104 to 96 excluding license headers, a decrease of 8 lines or 7.69%. Snapshot construction fell from three to one. Neither figure measures elapsed time. Local distribution and portal code are separate investments.

## Reconcile the rejected estimate

The earlier proposal budgeted 1,540 Rust lines, a gross increase of 339. Twenty lines covered internal improvements. The other 319 combined replacement work with new capability. That estimate could not answer what the same product would cost.

## How to read a change

- A transfer between crates nets to zero when behavior and implementation are unchanged.
- A replacement must keep the original fixture or disclose the changed contract.
- A new deployment path or dashboard is a separate investment.
- A correctness repair has its own regression case. Retiring a broken test earns no savings.
- A reduction requires a measured comparable implementation with equivalent test evidence.

The 1,540-line forecast is historical planning evidence. Use the dashboard for the revised build.

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
