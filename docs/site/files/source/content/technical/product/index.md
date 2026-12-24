# Try a missing-test check

[Install with mise](mise.html) · [Use Cargo](cargo.html) · [Installation guide](../../files/install.md)

Use the command-line program for a quick experiment or embed [the libraries](libraries.html) directly. The example below uses only local files and sends no test commands for execution.

## 1. Record the independent plan

From a new empty directory, run these commands with the installed executable on your path.

```sh
printf '%s\n' '{"id":"release","tests":[{"id":"A"},{"id":"B"}]}' > plan.json
printf '%s\n' '[{"id":"A","status":"pass"}]' > observed.json
hanaden-utcrs report plan.json observed.json
```

The report should include B in the missing list and return a negative gate. Examine the JSON and exit status before continuing.

## 2. Restore B without changing the plan

```sh
printf '%s\n' '[{"id":"A","status":"pass"},{"id":"B","status":"pass"}]' > observed.json
hanaden-utcrs report plan.json observed.json
hanaden-utcrs publish plan.json observed.json report
```

Expect two passes. Open `report/index.html` from disk. The output directory also contains `report.json` and `junit.xml`.

## Where the evidence travels

```mermaid
flowchart TD
  Plan["Reviewed test inventory"] --> Rollup["Suite roll-up"]
  Runner["Test runner"] --> Adapter["Format adapter"]
  Adapter --> Rollup
  Rollup --> Published["Report snapshot"]
  Prior["Prior observations"] --> Compare["Regression comparison"]
  Adapter --> Compare
  Compare --> Published
  Coverage["Coverage input"] --> Published
  Published --> Reader["HTML for reviewers"]
  Published --> Pipeline["JSON and JUnit for CI"]
```

[Deployment options](deployment.html) · [Open the quality dashboard](../../quality/index.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
