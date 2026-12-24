# UTCRS engineering snapshot · 2026-12-24

Copyright © 2026 Frederick Bloom · AGPL-3.0-only

The original archive digest is ca90336b4d69bdddef1fc4139bbdb6dbe02ef7fd485f806a30677f3d9304cbd5.
Only baseline aggregates and fixtures needed for comparison are retained.

## Reconciliation

All counts are physical lines including blanks. Original 1,201 Rust lines
plus 45 browser lines become 1,456 and 48. Of the 258-line change, −24 is
matched refactoring, +250 is service and control work and +32 is copyright
notices. The 250 includes 201 lines in service.rs excluding its notice, 19
integration and settings lines and 30 lines of transport and ownership checks.
The attribution is a source review, not an independent binary equivalence proof.
All 12,303 original IDs ran. The original Unix socket test remains unresolved.

Of the 13 domain pairs only reporting changed beyond notices. Its provider
moved from 104 lines to 96 plus one notice. The other 12 pairs kept their
behavior. Reporting now constructs one snapshot per CLI publication, down
from three. The shared input and coverage readers save 16 net CLI lines.
The SDK still exports all 13 components. Reporting has 12 first-party crates
in its dependency closure. Architecture candidates include the reporting
snapshot, profile-driven service lifecycle and filesystem artifact staging.

The maintained executable reduction goal is unmet at gross scope. Cost data
separates authored implementation, tests, engineering scripts, template,
documentation and generated source. Additional tests are an investment in new
control surfaces and detection of missing expected cases. Configuration growth
includes common licensing and registry policy. Historical scripts were denser
and build.rs now contains the formatted contract generator. The portal itself
is separate scope. Exclude generated HTML, LLVM listings, JUnit, evidence,
lockfiles, vendor libraries and binary assets from maintained source totals.

## Limits

A socket syscall probe returned EPERM here. The original run lacks enough
information to prove its root cause. Local TCP is restricted to non-executing
operations and does not replace the historical private Unix service. The
coverage denominator includes engineering tasks and generated contract code.
CPU time, peak memory and short-run wall time vary by host. No benchmark result
establishes production capacity. No remote registry, OCI runtime, public site
or multi-host deployment is qualified by this snapshot.
