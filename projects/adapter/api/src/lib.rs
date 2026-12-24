// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub type Decoder = fn(&str) -> anyhow::Result<Vec<model::Observation>>;
