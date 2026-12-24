// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub const VERSION: &str = "urn:utcrs:schema:envelope:v1.1.0";
pub type Validator = fn(&model::Event) -> anyhow::Result<()>;
