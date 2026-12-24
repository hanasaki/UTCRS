# Who decides whether to ship?

A release owner needs to know what was tested, what changed and how much uncertainty remains. The working revision of UTCRS is under review. No version has been approved for release here.

## One failure deserves a decision

In the original run, **12,302 of 12,303** tests passed. The failed local socket check was one of just 15 system and contract checks. Thousands of successful combinations in other suites cannot establish whether that service works.

| Decision | Evidence to request |
|---|---|
| Can we trust the count? | A planned inventory independent of the observed run |
| Did the defect return? | An individual test ID and its result on both revisions |
| Did reuse reduce maintenance? | A second consumer, a dependency list and a scope-adjusted comparison |
| Is the package usable? | An install and test outside the development workspace |

[Inspect the current evidence](../../quality/index.html) · [Read the engineering review (PDF)](../../files/engineering-review.pdf)

## From one decision to the next

Each discrepancy returns to a work item. The engineer records a failing example, implements the smallest useful fix and runs the related suites again. The release owner reviews the resulting evidence and unresolved limitations.

[How Frederick Bloom challenged the design](leadership.html) · [See the technical pipeline](../../technical/delivery/index.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
