> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Site and export contract
The two audience menus share a single publication record. A build carrying pdf=true must ship both snapshots inside the site directory. Keep all URLs relative so repository subpaths and local files work. Repository readers can open the same documents from README.

```mermaid
flowchart TD
    Inputs["Inventory and observations"] --> Publisher
    Markdown["Markdown and Mermaid"] --> Publisher
    Metrics["LLVM and build logs"] --> Publisher
    Publisher --> Product
    Publisher --> Technical
    Product --> Business["downloads/product.pdf"]
    Technical --> Engineering["downloads/technical.pdf"]
    Business --> Verification
    Engineering --> Verification
    Verification --> Preview
```

## Acceptance tests
- The Product view explains the value of test completeness, pilot steps, decision criteria and limitations. The business export uses the same product material and measured facts.
- Technical includes architecture, process, code boundaries, build, examples, coverage and a searchable inventory. Its PDF includes diagrams, build evidence and every observed case ID and status.
- Both downloads remain visible on each view. Each file begins with a PDF signature. Browser clicks must resolve within a local project subpath. Test extracted PDF text against the results ledger.
- Technical navigation derives the document tabs from the Markdown inventory. Local assets supply Markdown, sanitization and Mermaid. No CDN, remote fonts or analytics.
- Publish the complete site directory as one unit after approval. GitHub repository file browsing alone does not serve the application. Confirm site access controls separately before hosting private evidence.
