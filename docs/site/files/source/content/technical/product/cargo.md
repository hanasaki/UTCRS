# Publish Cargo packages

**Filesystem publication is the default.** The working build packaged 28 crates. The development-only build task stays in the workspace. Independent consumers exercised the reporting library and complete SDK, and an isolated installation exercised the CLI. No public or private remote registry upload or remote verification has taken place.

## Local producer

On Linux, review the checkout and [installation instructions](../../files/install.md). Use the pinned toolchain and install the system prerequisites. From the checkout root, initialize the tool and dependency caches while connected.

```sh
mise trust
mise install
mise exec -- cargo fetch --locked
mise exec -- just verify-install
```

Use `just publish-local` to build and stage packages without running the installation tests. `just verify` includes the workspace tests. The package step creates archives locally. A registry name supplied to Cargo's packaging command determines dependency handling and does not upload a package.

| Output | Purpose |
|---|---|
| `target/package` | Cargo package archives |
| `target/repository/cargo/<version>/<digest>` | Registry snapshot with index, checksums and consumer configuration |
| `target/verification/consumer` | Reusable build cache for the independent checks |

Set `UTCRS_REPOSITORY` to use a persistent directory. Keep the printed registry path. The digest distinguishes drafts that use the same version. Regenerate the configuration after moving the repository to a different absolute path.

## Local consumer

Use the printed registry directory to check `sha256sum -c SHA256SUMS` against a trusted manifest. In a separate Rust application add this dependency for 0.0.1.

```toml
[dependencies]
hanaden-utcrs-reporting = { version = "=0.0.1", registry = "utcrs" }
```

Run the command below from the consumer directory with `REGISTRY` set to the printed absolute path. The snapshot contains first-party packages. External dependencies must be available in the Cargo cache or a configured mirror.

```sh
cargo build --offline --config "$REGISTRY/config.toml"
```

## Remote registry procedure · future approval required

1. Select a private Cargo-compatible service or crates.io. Review the licenses, package metadata, asset inclusion and registry eligibility of every dependency.
2. For a private service configure a named registry in Cargo configuration. Use its actual index URL, credential provider and upload endpoint. SSH transfer alone cannot implement Cargo's publication API.
3. Keep publishing disabled for development tools. The 28 deliverables inherit the workspace publication setting. After authorization, set the workspace publish allowlist to the intended registry and verify dependency routing. The build task remains private. Use a dry run on each eligible package, beginning with dependencies that already resolve there.
4. Publish each approved version once in dependency order. Confirm index visibility before moving to dependent packages. Do not overwrite a published release with a draft rebuild.
5. Resolve the SDK, reporting library and CLI from a new consumer with no workspace overrides. Record package identities and compare results against the local installation evidence.

[Cargo registry reference](https://doc.rust-lang.org/cargo/reference/registries.html) · [Install the executable with mise](mise.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
