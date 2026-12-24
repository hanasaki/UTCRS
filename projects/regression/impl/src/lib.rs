// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use model::*;
pub use regression_api::*;
pub fn compare(old: &[Observation], new: &[Observation]) -> Delta {
    fn index(v: &[Observation]) -> std::collections::BTreeMap<String, Status> {
        let mut m = std::collections::BTreeMap::new();
        for o in v {
            m.entry(o.id.clone())
                .and_modify(|x| *x = Status::Error)
                .or_insert(o.status);
        }
        m
    }
    let (a, b) = (index(old), index(new));
    let mut d = Delta::default();
    for (id, x) in &a {
        match b.get(id) {
            None => d.removed.push(id.clone()),
            Some(y) if x != y => {
                d.changed.push(id.clone());
                if *x == Status::Pass {
                    d.regressed.push(id.clone())
                } else if *y == Status::Pass {
                    d.fixed.push(id.clone())
                }
            }
            _ => (),
        }
    }
    d.added = b.into_keys().filter(|id| !a.contains_key(id)).collect();
    d
}
