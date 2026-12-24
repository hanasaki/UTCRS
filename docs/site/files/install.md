<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Local distribution and installation

Copyright © 2026 Frederick Bloom

Build from the project root on Linux. Install mise with support for HTTP backend
local files (tested with 2026.12.16), Rust and just as pinned in mise.toml,
a C compiler, Bash, jq, GNU tar, gzip and coreutils. Review the configuration
before trusting the checkout. On a fresh machine, populate the dependency cache first.

```bash
mise trust
mise install
mise exec -- cargo fetch --locked
mise exec -- just verify-install
```

The last command builds the host executable, packages the crates, publishes to
the local filesystem and tests installations offline. `just verify` also runs
the workspace tests. `just publish-local` stops before installation checks.
No remote publication occurs. Keep Cargo registry uploads disabled.

## Outputs

The publisher prints two directories. Set `UTCRS_REPOSITORY` to override
the default `target/repository` root, for example on a mounted filesystem.
Regenerate the configs if the absolute mount path changes.

- `mise/hanaden-utcrs/<version>/<host>/` contains a native archive, its generated
  mise.toml and SHA256SUMS. The CLI and server share this executable.
- `cargo/<version>/<digest>/` contains an indexed local registry, config.toml
  and SHA256SUMS. The digest isolates repeated builds of one draft version
  from Cargo's source cache. The development-only xtask is excluded.
- `target/package/` holds Cargo's original archives. The binary is built with
  the workspace lockfile. Consumers of the packages resolve their own lockfiles.
  First-party packages are local. External dependencies need a populated Cargo
  cache or a configured mirror.

## Use a published build

In the printed mise directory, inspect mise.toml, verify SHA256SUMS against a
trusted copy, then run:

```bash
sha256sum -c SHA256SUMS
mise trust
MISE_OFFLINE=true mise install
mise exec -- hanaden-utcrs --version
mise exec -- hanaden-utcrs --help
```

Use a fresh mise data directory when testing successive drafts with the same
version. The automatic checks do this and exercise pipe ping, idempotent
reinstallation, removal and rejection of an incorrect checksum.

To use the reporting library independently, add the following to an external
Rust project's dependencies, substituting the actual version.

```toml
[dependencies]
hanaden-utcrs-reporting = { version = "=0.0.1", registry = "utcrs" }
```

Pass the printed registry configuration to `cargo build --offline --config
/path/to/registry/config.toml`. The installation test builds two independent
consumers, first with reporting alone and then with the complete SDK. It
also installs the CLI from the packaged crate into an isolated directory,
redirecting its normalized SDK dependency to this local registry. See
`scripts/distribution-test.sh` for the exact checks. An installation pass
does not certify service behavior, version rollback or container deployment.

## Future registry publication · opt-in only

The filesystem repository has no upload API. Keep `publish = false` for
development. For a separately authorized release, work from a clean reviewed
commit. Confirm version, licensing, ownership of names, metadata and the
destination. Keep xtask private.

1. Choose one explicit registry allowlist in the workspace package defaults,
   either `publish = ["hanaden"]` for a configured private registry or
   `publish = ["crates-io"]` for public distribution. Check the effective
   metadata of every intended package. A private registry requires its index
   URL, compatible upload API and a credential provider. SSH access to a Git
   index alone cannot accept Cargo uploads. Keep credentials out of this tree.
2. For a private release, set `registry = "hanaden"` on internal workspace
   dependencies so archived manifests resolve private siblings correctly.
   Keep external dependencies on their intended sources. A public release
   must resolve all non-development dependencies through crates.io.
3. Regenerate the dependency order from the current checkout and inspect it.
   This lists dependencies before their consumers. Cargo handles package
   ordering for the workspace commands.

```bash
cargo metadata --locked --no-deps --format-version=1 |
  jq -r '.packages[] | select(.name!="hanaden-utcrs-xtask") |
    .name as $p | .dependencies[] | select(.path != null and .kind!="dev") |
    "\(.name) \($p)"' | tsort
```

4. Set `REGISTRY` explicitly, repeat qualification against that destination
   and inspect the generated manifests. These commands prepare and check the
   packages without uploading them. They may contact a registry.

```bash
cargo package --workspace --exclude hanaden-utcrs-xtask --registry "${REGISTRY:?}" --locked
cargo publish --workspace --exclude hanaden-utcrs-xtask --registry "${REGISTRY:?}" --locked --dry-run
```

5. Only with separate approval for the exact destination and version, invoke
   the following command. Publication can be partially successful. Verify
   each indexed version before retrying any failed package, then repeat the
   independent consumer tests against the actual registry.

```bash
cargo publish --workspace --exclude hanaden-utcrs-xtask --registry "${REGISTRY:?}" --locked
```

See [Cargo registries](https://doc.rust-lang.org/cargo/reference/registries.html)
and [Cargo publish](https://doc.rust-lang.org/cargo/commands/cargo-publish.html).
