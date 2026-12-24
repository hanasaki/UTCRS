# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
# Sourced by distribution.sh. Keep installation state out of the user's mise profile.
(cd "$dist" && sha256sum -c SHA256SUMS)
(cd "$registry" && sha256sum -c --quiet SHA256SUMS)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
(
  cd "$tmp"
  export MISE_DATA_DIR="$tmp/data" MISE_CACHE_DIR="$tmp/cache" MISE_CONFIG_DIR="$tmp/config"
  export MISE_STATE_DIR="$tmp/state" MISE_OFFLINE=true
  cp "$dist/mise.toml" .
  mise trust
  mise install
  [[ $(mise which "$app") == "$tmp/data/"* ]]
  mise exec -- "$app" --version | jq -e --arg v "$version" '.version==$v'
  echo '{"id":"probe","op":"ping"}' | mise exec -- "$app" pipe |
    jq -e --arg v "$version" '.id=="probe" and .result.version==$v'
  mise install
  mise uninstall "http:$app@$version"
  # Replace the expected checksum, never the published artifact.
  sed -i 's/sha256:[a-f0-9]*/sha256:0000000000000000000000000000000000000000000000000000000000000000/' mise.toml
  mise trust
  if MISE_CACHE_DIR="$tmp/fresh" mise install > negative.log 2>&1; then
    echo "mise accepted a mismatched checksum" >&2; exit 1
  fi
  grep -Eiq 'checksum mismatch|hash mismatch' negative.log
  echo 'Verified rejection of incorrect checksum'
)
# Resolve the reporting library independently before accepting the complete SDK.
mkdir "$tmp/src"
for package in "$app-reporting" "$app"; do
  cat > "$tmp/Cargo.toml" <<EOF
[workspace]
[package]
name = "external-consumer"
version = "$version"
edition = "2024"
[dependencies]
subject = { package = "$package", version = "=$version", registry = "utcrs" }
EOF
  prefix=''
  if [[ $package == "$app" ]]; then prefix='reporting::'; fi
  echo "fn main() { assert!(subject::${prefix}junit(&[]).contains(\"testsuite\")); }" > "$tmp/src/main.rs"
  cargo run --offline --config "$registry/config.toml" --manifest-path "$tmp/Cargo.toml" \
    --target-dir "$target/verification/consumer"
done
# Cargo install reads the normalized CLI manifest. Resolve its SDK dependency
# against this local snapshot rather than the default crates.io registry.
config=()
if [[ -f .cargo/config.toml ]]; then config+=(--config "$PWD/.cargo/config.toml"); fi
cargo install --offline --debug "${config[@]}" --config "$registry/config.toml" \
  --config "patch.crates-io.$app.registry='utcrs'" --config "patch.crates-io.$app.version='=$version'" \
  --registry utcrs --root "$tmp/install" --target-dir "$target/verification/consumer" \
  "$app-cli" --version "=$version"
"$tmp/install/bin/$app" --version | jq -e --arg v "$version" '.version==$v'
echo 'Verified local installation and independent consumers'
