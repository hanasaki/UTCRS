// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub type Reporter = fn(&model::Suite, &[model::Observation]) -> anyhow::Result<model::Report>;
pub trait Publisher {
    fn publish(&self, dir: &std::path::Path) -> anyhow::Result<()>;
}
