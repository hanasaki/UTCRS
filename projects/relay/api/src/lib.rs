// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub type Forward = fn(&model::Event) -> anyhow::Result<()>;
