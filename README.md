# Hanaden UTCRS 0.0.1 · Development

Copyright © 2026 Frederick Bloom · [AGPL-3.0-only](LICENSE)

UTCRS compares an expected test inventory with observed execution. A green runner
alone cannot establish that every required case ran. Use the Rust libraries, SDK,
CLI, local pipeline or restricted loopback service.

[Product and engineering portal](docs/site/index.html) · [Quality dashboard](docs/site/quality/index.html) · [Commands](projects/cli/commands.md) · [Service profiles](projects/cli/service.md) · [Install and publish](engineering/install.md)

Open docs/site/index.html locally in a browser after extraction. All assets are relative.
For GitHub Pages, the prepared source is main /docs with the portal under /site/.
Review visibility first. Source listings are included in the site.

## Build and qualify

Use Linux x86-64, Rust 1.92.0, a C toolchain, jq, GNU coreutils, Bubblewrap,
util-linux and procps. Review mise.toml before trusting it. Run from the root.

    mise trust
    mise install
    mise exec -- cargo fetch --locked
    mise exec -- just check
    mise exec -- just test
    mise exec -- just verify-install

The archive and indexed filesystem repository are staged under target/repository.
Remote publication is disabled. A failed workspace test blocks promotion.
The captured run has one open Unix socket failure. Run on a host permitting
user namespaces and local socket creation. Never disable the test to pass the gate.
Use just build then docker build -t hanaden-utcrs:0.0.1 . for local container review.

## Recreate the evidence

Install Node.js 22+ for the template and nightly Rust for LLVM branch instrumentation.

    rustup toolchain install nightly-2025-12-11 --profile minimal --component llvm-tools
    (cd docs/site/files/source && node build.cjs)
    mise exec -- just site

The site target writes review evidence even when the test gate returns nonzero.
Review fixtures/expected.json separately from discovery. Use stable IDs for added
cases. The historical aggregates, cost ledger and benchmark samples in engineering/
are dated comparison inputs. Refresh them explicitly when producing another snapshot.
Use scripts/bench.sh OLD NEW PLAN OBSERVATIONS with GNU time and a known failing
fixture for direct performance comparisons. No old executable is shipped.

[Engineering process review](docs/site/files/engineering-review.pdf) · [License and notices](NOTICE)

## Browser checks

With Playwright installed and Chromium available, run `node scripts/browser.cjs`
from the root. Set CHROMIUM to the executable path for a system installation.
The browser checks local links, live Mermaid rendering, filtering, pagination
and horizontal overflow at phone and desktop widths. Keep the site and
source private unless you intend to expose source-level coverage.
