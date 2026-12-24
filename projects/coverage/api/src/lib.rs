// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
#[derive(Default, serde::Serialize, Debug)]
pub struct Coverage {
    pub lines: std::collections::BTreeMap<String, bool>,
    pub branches: std::collections::BTreeMap<String, bool>,
    pub functions: std::collections::BTreeMap<String, bool>,
}
impl Coverage {
    pub fn add(&mut self, other: Self) {
        for (m, o) in [
            (&mut self.lines, other.lines),
            (&mut self.branches, other.branches),
            (&mut self.functions, other.functions),
        ] {
            for (k, b) in o {
                *m.entry(k).or_default() |= b;
            }
        }
    }
}
