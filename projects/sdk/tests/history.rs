// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{model::*, reporting::report};
#[test]
fn silent_drop() {
    let mut s = Suite::new("BATS");
    let mut v = vec![];
    for n in 1..=416 {
        let id = format!("BATS-{n}");
        s.tests.push(Case::new(&id));
        if n <= 310 {
            v.push(Observation::new(&id, Status::Pass));
        }
    }
    let r = report(&s, &v).unwrap();
    assert_eq!(r.missing.len(), 106);
    assert_eq!(r.passed, 310);
    assert!(!r.ok);
}
#[test]
fn control_id() {
    let mut s = Suite::new("s");
    s.tests.push(Case::new("one\ntwo"));
    assert!(report(&s, &[]).is_err());
}
