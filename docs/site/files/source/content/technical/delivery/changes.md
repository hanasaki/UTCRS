# Change history

## 24 December 2026 · Working revision

The reporting path now builds a single snapshot instead of three. Its Rust implementation fell from 104 to 96 lines excluding license headers. That eight-line reduction belongs to reporting alone. See the dashboard for the system comparison.

Local packaging produced 28 Cargo packages. Independent reporting and SDK consumers, CLI installation and the mise archive checks passed. The local socket check remains blocked by an observed operating-system permission error in this environment. These results support a development preview only.

[Publish Cargo packages](../product/cargo.html) · [Install via mise](../product/mise.html)

The project now separates review of the product from review of delivery evidence. This portal uses the Hanaden template. Each module retains its context when the reader switches between business and technical views.

- [Current qualification](../../quality/index.html) records observations about the working tree.
- [Engineering decisions](../../business/delivery/leadership.html) explain how human review changed the architecture plan.
- [The comparison ledger](comparison.html) separates original scope from packaging and presentation work.

The version remains 0.0.1 during review. No release tag or production approval is implied.

## Earlier 0.0.1 delivery · Reference point

The original workspace included 13 pairs of domain crates, an SDK facade, CLI and build task. Its archived run contained 12,303 tests and one failure in the local socket path. The log is insufficient to attribute the failure to one operating-system operation.

The reference point is preserved for comparison. A passing rerun would establish behavior under the new conditions without changing the archived result.

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
