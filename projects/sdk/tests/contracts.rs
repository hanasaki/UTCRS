// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{model::*, *};
#[test]
fn formats() {
    for (f, s, x) in [
        ("go", r#"{"Test":"test","Action":"pass"}"#, Status::Pass),
        (
            "legacy",
            r#"{"test_id":"test","outcome":"failed"}"#,
            Status::Fail,
        ),
        (
            "trx",
            r#"<UnitTestResult testName="test" outcome="NotExecuted"/>"#,
            Status::Skip,
        ),
        ("cargo", "test test ... FAILED", Status::Fail),
        ("tap", "1..1\nnot ok 1 - test", Status::Fail),
        ("bats", "ok 1 test # SKIP nothing\n1..1", Status::Skip),
    ] {
        let v = adapter::decode(f, s).unwrap();
        assert_eq!((&v[0].id, v[0].status), (&"test".to_string(), x))
    }
    let v = [Status::Pass, Status::Fail, Status::Skip, Status::Error]
        .map(|s| Observation::new("a&<>", s));
    assert_eq!(
        adapter::decode("junit", &reporting::junit(&v))
            .unwrap()
            .iter()
            .map(|o| o.status)
            .collect::<Vec<_>>(),
        v.map(|o| o.status)
    );
    for (f, s) in [
        ("tap", "1..3\nok 1 a"),
        ("tap", "Bail out!"),
        ("trx", "<"),
        ("other", ""),
        ("cargo", "test hi ... xx"),
        ("go", "{}"),
        ("tap", "1..1\n1..1"),
    ] {
        assert!(adapter::decode(f, s).is_err())
    }
}
#[test]
fn legacy() {
    let s = include_str!("../fixtures/example-stream-03.jsonl");
    assert_eq!(adapter::decode("legacy", s).unwrap()[0].id, "TEST-100");
    assert_eq!(evidence::parse(s).unwrap().len(), 10)
}
#[test]
fn xml() {
    for s in [
        r#"<sourcefile name="x"><line nr="3" ci="4"/></sourcefile>"#,
        r#"<class filename="x"><line number="3" hits="1"/></class>"#,
    ] {
        assert_eq!(
            coverage::summary(&coverage::parse(s).unwrap())["lines"]["covered"],
            1
        )
    }
    assert_eq!(
        coverage::parse("SF:hi\nDA:1,2\nFNDA:1,x\nend_of_record")
            .unwrap()
            .functions
            .len(),
        1
    );
    for s in ["", "DA:1,0", "SF:a\nBRDA:2", "SF:a\nDA:x,1"] {
        assert!(coverage::parse(s).is_err())
    }
}
#[test]
fn invalid() {
    let mut s = Suite::new("x");
    assert!(inventory::discover(&s).is_err());
    let mut c = Case::new("t");
    s.tests.push(c.clone());
    s.suites.push(s.clone());
    assert!(inventory::discover(&s).is_err());
    s.suites.clear();
    s.tests.push(c.clone());
    assert!(inventory::discover(&s).is_err());
    assert_eq!(execution::execute(&c).status, Status::Error);
    c.argv = vec!["/missing-404".into()];
    assert_eq!(execution::execute(&c).status, Status::Error);
    c.argv = vec!["sleep".into(), "2".into()];
    c.timeout_ms = 10;
    assert_eq!(execution::execute(&c).status, Status::Timeout)
}
#[test]
fn retry() {
    let mut s = Suite::new("r");
    s.tests.push(Case::new("x"));
    let v = [
        Observation::new("x", Status::Fail),
        Observation::new("x", Status::Pass),
        Observation::new("extra", Status::Pass),
    ];
    let r = reporting::report(&s, &v).unwrap();
    assert_eq!(r.flaky, ["x"]);
    assert_eq!(r.unexpected, ["extra"]);
    assert!(!r.ok);
    assert_eq!(regression::compare(&v, &[]).removed.len(), 2);
    assert_eq!(regression::compare(&[], &v).added.len(), 2)
}
#[test]
fn boundaries() {
    let mut s = Suite::new("a");
    let c = Case::new("x");
    s.tests.push(c.clone());
    for (i, x) in ["", "timeout", "exit", "reason"].iter().enumerate() {
        let mut bad = c.clone();
        match i {
            0 => bad.id = x.to_string(),
            1 => bad.timeout_ms = 0,
            2 => bad.exit = 300,
            _ => bad.exit = 1,
        };
        assert!(
            inventory::discover(&Suite {
                id: "z".into(),
                tests: vec![bad],
                suites: vec![]
            })
            .is_err()
        )
    }
    assert!(inventory::discover(&Suite::new(" ")).is_err());
    for x in 0..50 {
        let mut root = Suite::new(&x.to_string());
        root.suites.push(s);
        s = root
    }
    assert!(inventory::discover(&s).is_err());
    assert!(adapter::decode("tap", "# hi\n1..1\nok hi").is_ok());
    assert!(adapter::decode("cargo", "running 1 test\ntest hello ... ok").is_ok());
    assert!(coverage::parse("TN:test\n\nSF:file\nDA:1,0\nBRDA:1,1,1,-").is_ok());
    let v = Observation::new("x", Status::Pass);
    let mut r = Suite::new("r");
    r.tests.push(c.clone());
    assert!(!reporting::report(&r, &[v.clone(), v]).unwrap().ok);
    assert!(!suite::fold(&Suite::new("empty"), &Attempts::new()).ok);
    assert_eq!(
        regression::compare(
            &[Observation::new("a", Status::Fail)],
            &[Observation::new("a", Status::Skip)]
        )
        .changed
        .len(),
        1
    );
    let mut cmd = c;
    cmd.argv = vec!["/bin/true".into()];
    cmd.contains = "UTCRS_READY".into();
    assert_eq!(execution::jail(&cmd).status, Status::Fail);
    cmd.contains = "absent".into();
    assert_eq!(execution::jail(&cmd).status, Status::Fail);
    cmd.argv = vec!["/bin/sh".into(), "-c".into(), "sleep 0.3 &".into()];
    assert_eq!(execution::execute(&cmd).status, Status::Error);
}
#[test]
fn corrupt() {
    let raw = include_str!("../fixtures/jail.ndjson");
    let l = raw.lines().collect::<Vec<_>>();
    for data in [
        String::new(),
        l[1..].join("\n"),
        l[..3].join("\n"),
        raw.replacen("TEST_START", "TEST_END", 1),
        raw.replacen("TEST_END", "TEST_START", 1),
        raw.replacen("TEST_END", "RUN_START", 1),
    ] {
        assert!(evidence::replay(&data).is_err())
    }
    let mut e = evidence::parse(raw).unwrap()[1].clone();
    e.test_id = None;
    assert!(schema::validate(&e).is_err());
    e.payload = serde_json::Value::Null;
    assert!(schema::validate(&e).is_err());
    e.timestamp_zulu = "bad".into();
    assert!(schema::validate(&e).is_err());
    let mut v = l.clone();
    v.insert(2, l[1]);
    let more = v.join("\n").replacen("TEST_START", "LOG_EVENT", 1);
    assert!(evidence::replay(&more).is_err());
    let more = more.replace("LOG_EVENT", "COVERAGE_CHUNK");
    assert!(evidence::replay(&more).is_ok());
}
