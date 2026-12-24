// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
#[derive(Debug, Default, serde::Serialize)]
pub struct Delta {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub regressed: Vec<String>,
    pub fixed: Vec<String>,
    pub changed: Vec<String>,
}
