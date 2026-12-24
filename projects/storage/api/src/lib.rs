// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub trait Archive {
    fn save(&self, id: &str, raw: &str) -> anyhow::Result<()>;
    fn load(&self, id: &str) -> anyhow::Result<String>;
}
