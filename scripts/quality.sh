#!/usr/bin/env bash
# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
# A failed test must still produce reviewable evidence and a nonzero status.
set -euo pipefail
mkdir -p evidence docs/site/quality
rc=0
cargo test --workspace --locked --no-fail-fast >evidence/tests.log 2>&1 || rc=$?
cargo build --locked -p hanaden-utcrs-cli
app=${CARGO_TARGET_DIR:-target}/debug/hanaden-utcrs
"$app" ingest cargo evidence/tests.log >evidence/results.json
out=docs/site/quality
"$app" report fixtures/expected.json evidence/results.json >evidence/rollup.json || rc=$?
"$app" export evidence/results.json >"$out/junit.xml"
cargo xtask >evidence/packages.json
bash scripts/measure.sh || rc=$?
node scripts/quality.cjs
exit "$rc"
