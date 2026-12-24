# Distribute a binary with mise

**Local by default.** One native executable provides the CLI and local service. The generated configuration uses the mise HTTP backend with a filesystem URL. No registry account, listening server or custom plugin is required for the staged binary.

## Publish a local build

Review the [prerequisites and installation guide](../../files/install.md). From a prepared source checkout run the installation qualification.

```sh
mise exec -- just verify-install
```

The publisher prints the actual directory under `target/repository/mise/hanaden-utcrs/<version>/<host>`. Set `UTCRS_REPOSITORY` before building to select another repository root, including a mounted filesystem. The archive target must match the consumer host.

## Install from disk

Enter the printed mise directory and read the generated `mise.toml`. Compare the checksum manifest to a trusted copy before trusting the configuration. The archive URL and checksum are supplied by the producer.

```sh
sha256sum -c SHA256SUMS
mise trust
MISE_OFFLINE=true mise install
mise exec -- hanaden-utcrs --version
printf '%s\n' '{"id":"probe","op":"ping"}' | mise exec -- hanaden-utcrs pipe
```

Use a clean mise data directory for a new draft that retains the previous version number. Qualification checked installation, repeated installation, removal, the request ID and rejection of an incorrect checksum. These checks do not qualify the Unix socket service or prove cross-version rollback.

## Remote hosting · proposed procedure

1. Keep the validated archive unchanged. Copy it to versioned storage with an approved transfer mechanism such as SSH. A mounted directory can continue to use a filesystem URL after configuration regeneration.
2. For HTTPS hosting, replace the generated archive URL with its immutable HTTPS location. Preserve the archive SHA-256 and update the manifest for the changed configuration. Keep credentials outside the distributed files.
3. From an isolated setup install the pinned version with network access enabled. Compare the installed version, checksum and ping with local evidence. Test a corrupt checksum and verify recovery with a previous approved version.
4. Promote the URL only after reviewing the results. This remote route has not been deployed or tested for this revision.

[mise HTTP backend reference](https://mise.jdx.dev/dev-tools/backends/http.html) · [Publish the Rust libraries](cargo.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
