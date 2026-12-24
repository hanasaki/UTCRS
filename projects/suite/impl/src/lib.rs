// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use model::*;
pub use suite_api::*;
pub fn fold(s: &Suite, seen: &Attempts) -> Report {
    let mut r = Report {
        id: s.id.clone(),
        expected: s.tests.len(),
        ..Default::default()
    };
    for t in &s.tests {
        let Some(v) = seen.get(&t.id).filter(|v| !v.is_empty()) else {
            r.missing.push(t.id.clone());
            continue;
        };
        r.attempts += v.len();
        for o in v {
            r.work_ms = r.work_ms.saturating_add(o.ms)
        }
        if v.len() > 1 {
            r.repeated.push(t.id.clone());
            if v.iter().any(|x| x.status != v[0].status) {
                r.flaky.push(t.id.clone())
            }
        }
        match v[0].status {
            Status::Pass => r.passed += 1,
            Status::Fail => r.failed += 1,
            Status::Skip => r.skipped += 1,
            Status::Error => r.errors += 1,
            Status::Timeout => r.timeouts += 1,
        }
    }
    for c in &s.suites {
        let x = fold(c, seen);
        r.expected += x.expected;
        r.passed += x.passed;
        r.failed += x.failed;
        r.skipped += x.skipped;
        r.errors += x.errors;
        r.timeouts += x.timeouts;
        r.attempts += x.attempts;
        r.work_ms = r.work_ms.saturating_add(x.work_ms);
        r.missing.extend_from_slice(&x.missing);
        r.repeated.extend_from_slice(&x.repeated);
        r.flaky.extend_from_slice(&x.flaky);
        r.children.push(x)
    }
    r.ok = r.expected > 0 && r.expected == r.passed && r.repeated.is_empty();
    r
}
