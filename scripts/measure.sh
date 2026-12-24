#!/usr/bin/env bash
# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
set -euo pipefail
export RUSTUP_TOOLCHAIN=${UTCRS_NIGHTLY:-nightly-2025-12-11}
host=$(rustc -vV | awk '/^host:/{print $2}')
export PATH="$(rustc --print sysroot)/lib/rustlib/$host/bin:$PATH"
d=$PWD/target/instrumentation
mkdir -p "$d" evidence
profiles=$(mktemp -d "$d/run-XXXXXX")
trap 'rm -rf "$profiles"' EXIT
export CARGO_TARGET_DIR="$d" LLVM_PROFILE_FILE="$profiles/%m-%p.profraw" RUSTC_WORKSPACE_WRAPPER="$d/wrapper"
printf '#!/bin/bash\nexec "$@" -Cinstrument-coverage -Zcoverage-options=branch\n' > "$d/wrapper"
chmod +x "$d/wrapper"
rc=0
cargo test --frozen --workspace --no-fail-fast >evidence/instrumented.log 2>&1 || rc=$?
cargo build --workspace --frozen
"$d/debug/xtask" >evidence/packages.json
llvm-profdata merge --failure-mode=all -sparse "$profiles"/*.profraw -o "$d/merged"
objects=()
while read -r f; do objects+=(-object "$f");done < <(sed -n 's/.* (\(.*\/deps\/[^)]*\))$/\1/p' evidence/instrumented.log)
opts=("${objects[@]}" -object "$d/debug/hanaden-utcrs" -object "$d/debug/xtask" -instr-profile="$d/merged" -ignore-filename-regex='(/vendor/|/rustc/|/tests/|/\.cargo/)')
llvm-cov export "${opts[@]}" -summary-only > evidence/llvm.json
llvm-cov report "${opts[@]}" > evidence/coverage.txt
llvm-cov show "${opts[@]}" -show-branches=count -show-line-counts-or-regions > "$d/source.txt"
exit "$rc"
