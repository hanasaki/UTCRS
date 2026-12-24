# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
default:
    just --list
bootstrap:
    cargo build --workspace --frozen
build:
    cargo build --release --frozen -p hanaden-utcrs-cli
    mkdir -p bin
    install -m755 "${CARGO_TARGET_DIR:-target}/release/hanaden-utcrs" bin/
test:
    cargo test --workspace --frozen --no-fail-fast
inventory:
    mkdir -p evidence
    cargo xtask > evidence/packages.json
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --frozen -- -D warnings
vectors:
    cargo +nightly-2025-11-15 -Zscript scripts/vectors.rs
    cargo +nightly-2025-11-15 -Zscript scripts/pairs.rs
    cargo fmt --all
watch:
    bacon
site:
    bash scripts/quality.sh

# Build installable artifacts without uploading them.
package: build
    bash scripts/distribution.sh package

publish-local: package
    bash scripts/distribution.sh publish-local

verify-install: publish-local
    bash scripts/distribution.sh verify-install

verify: test verify-install
