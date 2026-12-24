# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
# Map Cargo metadata to the local registry index. First-party dependencies
# resolve inside this snapshot. External packages stay on their original source.
.packages[] | select(.name == $name) |
{
  name, vers: .version, cksum: $sha, features, yanked: false, links,
  deps: [.dependencies[] | {
    name: (.rename // .name),
    package: (if .rename then .name else null end),
    req, features, optional, default_features: .uses_default_features,
    target, kind: (.kind // "normal"),
    registry: (if .source then (.source | sub("^registry\\+"; "")) else null end)
  }]
}
