#!/usr/bin/env bash
# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
# Local only. Cargo owns the package format and dependency order.
set -euo pipefail
app=hanaden-utcrs
metadata=$(cargo metadata --offline --format-version=1 --no-deps)
target=$(jq -er '.target_directory' <<<"$metadata")
version=$(jq -er --arg name "$app" '.packages[] | select(.name==$name) | .version' <<<"$metadata")
host=$(rustc -vV | awk '/^host:/{print $2}')
base=$(realpath -m "${UTCRS_REPOSITORY:-$target/repository}")
# Cargo caches extracted crates by registry + version. Distinguish draft rebuilds.
if [[ ${1:-} != package ]]; then
  digest=$(cd "$target/package" && sha256sum "$app"*"-$version.crate" | sha256sum | cut -d' ' -f1)
  registry=$base/cargo/$version/$digest
fi
dist=$base/mise/$app/$version/$host
archive=$app-$version-$host.tar.gz
case ${1:-} in
  package)
    # Library consumers resolve dependencies themselves. Keep the workspace
    # lockfile for the binary build. Verify the archives in a separate step.
    cargo package --workspace --exclude "$app-xtask" --offline --allow-dirty \
      --registry crates-io --no-verify --exclude-lockfile
    ;;
  publish-local)
    mkdir -p "$dist" "$registry"
    tar -czf "$dist/$archive" LICENSE NOTICE -C "$target/release" "$app"
    # Harvest candidate: registry index derived from metadata, not a second dependency list.
    while read -r name; do
      file="$name-$version.crate"
      cp "$target/package/$file" "$registry/"
      prefix="$registry/index/${name:0:2}/${name:2:2}"
      mkdir -p "$prefix"
      jq -ec --arg name "$name" --arg sha "$(sha256sum < "$registry/$file" | cut -d' ' -f1)" \
        -f scripts/distribution-index.jq <<<"$metadata" > "$prefix/$name"
    done < <(jq -r --arg skip "$app-xtask" '.packages[].name | select(.!=$skip)' <<<"$metadata")
    file_url() { jq -rn --arg path "$1" '"file://" + ($path | split("/") | map(@uri) | join("/"))'; }
    # Use a file URL as the registry identity, with a local filesystem source.
    cat > "$registry/config.toml" <<EOF
[registries.utcrs]
index = "$(file_url "$registry/index")"
[source.utcrs]
registry = "$(file_url "$registry/index")"
replace-with = "snapshot"
[source.snapshot]
local-registry = $(jq -Rn --arg dir "$registry" '$dir')
EOF
    cat > "$dist/mise.toml" <<EOF
[tools."http:$app"]
version = "$version"
url = "$(file_url "$dist/$archive")"
checksum = "sha256:$(sha256sum < "$dist/$archive" | cut -d' ' -f1)"
EOF
    (cd "$registry" && sha256sum *.crate index/*/*/* config.toml > SHA256SUMS)
    (cd "$dist" && sha256sum "$archive" mise.toml > SHA256SUMS)
    printf '%s\n' "$dist" "$registry"
    ;;
  verify-install)
    source scripts/distribution-test.sh
    ;;
  *) echo 'Expected package, publish-local or verify-install' >&2; exit 2 ;;
esac
