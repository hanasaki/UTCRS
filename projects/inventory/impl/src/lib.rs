// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Result, ensure};
pub use inventory_api::*;
pub fn discover(root: &model::Suite) -> Result<Inventory> {
    fn walk(
        s: &model::Suite,
        depth: u8,
        groups: &mut std::collections::BTreeSet<String>,
        out: &mut Inventory,
    ) -> Result<()> {
        ensure!(
            depth <= 48
                && !s.id.trim().is_empty()
                && groups.insert(s.id.clone())
                && (!s.tests.is_empty() || !s.suites.is_empty()),
            "invalid, empty or repeated suite {}",
            s.id
        );
        for t in &s.tests {
            ensure!(
                !t.id.chars().any(char::is_control)
                    && !t.id.trim().is_empty()
                    && t.timeout_ms > 0
                    && (0..=255).contains(&t.exit)
                    && (t.exit == 0 || !t.contains.is_empty())
                    && out.insert(t.id.clone(), t.clone()).is_none(),
                "invalid or duplicate test {}",
                t.id
            )
        }
        for c in &s.suites {
            walk(c, depth + 1, groups, out)?
        }
        Ok(())
    }
    let mut inv = Inventory::new();
    walk(root, 0, &mut Default::default(), &mut inv)?;
    Ok(inv)
}
