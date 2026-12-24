// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};
const BIN: &str = env!("CARGO_BIN_EXE_hanaden-utcrs");
fn dir(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("utcrs-{}-{name}", std::process::id()));
    fs::create_dir(&p).unwrap();
    p
}
fn cmd(args: &[&str], code: i32) -> String {
    let o = Command::new(BIN).args(args).output().unwrap();
    assert_eq!(
        o.status.code(),
        Some(code),
        "{args:?} {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
fn pipe(args: &[&str], data: &str) -> String {
    let mut p = Command::new(BIN)
        .args(args)
        .env("UTCRS_TRACE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
    let o = p.wait_with_output().unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout).unwrap()
}
#[test]
fn streams() {
    let raw = include_str!("../jail.json");
    let s: Value = serde_json::from_str(raw).unwrap();
    let req = json!({"op":"run","suite":s,"id":1});
    let mut msg = format!("{req}\ninvalid\n");
    for q in [
        json!({"op":"ping"}),
        json!({"op":"ingest","format":"tap","data":"1..1\nok 1 hi"}),
        json!({"op":"coverage","data":"SF:file\nDA:1,1"}),
        json!({"op":"report","suite":s,"observations":[]}),
        json!({"op":"no"}),
    ] {
        msg += &format!("{q}\n")
    }
    let r: Vec<Value> = pipe(&[], &msg)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(r.len(), 7);
    assert_eq!(r[0]["result"]["report"]["ok"], true);
    assert!(r[1].get("error").is_some());
    assert_eq!(r[2]["result"]["version"], "0.0.1");
    assert_eq!(r[3]["result"][0]["id"], "hi");
    assert_eq!(r[4]["result"]["lines"]["covered"], 1);
    assert_eq!(r[5]["result"]["ok"], false);
    assert!(r[6].get("error").is_some());
    let events = r[0]["result"]["events"].as_array().unwrap();
    let mut nd = String::new();
    for e in events {
        nd += &format!("{e}\n")
    }
    let replay = json!({"op":"replay","data":nd});
    let val = json!({"op":"validate","event":events[0]});
    assert_eq!(pipe(&["relay"], &nd), nd);
    assert_eq!(
        pipe(&["pipe"], &format!("{replay}\n{val}\n"))
            .matches("\"result\":")
            .count(),
        2
    )
}
#[test]
fn socket() {
    let d = dir("socket");
    let p = d.join("run");
    let path = p.to_str().unwrap();
    let mut service = Command::new(BIN)
        .args(["serve", path])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if p.join("utcrs.sock").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10))
    }
    let ping = r#"{"op":"ping","id":4}"#;
    let o = Command::new(BIN)
        .args(["request", path, ping])
        .output()
        .unwrap();
    let _ = service.kill();
    let startup = service.wait_with_output().unwrap();
    assert!(
        o.status.success(),
        "socket request failed: {:?}; service: {:?}",
        o,
        startup
    );
    assert_eq!(String::from_utf8(o.stdout).unwrap(), pipe(&[], ping));
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn commands() {
    let d = dir("commands");
    let f = |n: &str| d.join(n).to_str().unwrap().to_owned();
    let (s, r, b, t, o, l, x) = (
        &f("suite"),
        &f("run"),
        &f("db"),
        &f("tap"),
        &f("obs"),
        &f("lcov"),
        &f("xml"),
    );
    fs::write(s, include_str!("../jail.json")).unwrap();
    for k in ["help", "doctor", "--version"] {
        assert!(!cmd(&[k], 0).is_empty())
    }
    cmd(&["invalid"], 2);
    cmd(&["inventory", s], 0);
    cmd(&["run", s, r], 0);
    cmd(&["run", s, r], 2);
    cmd(&["run-trusted", s, &f("host")], 1);
    cmd(&["validate", r], 0);
    cmd(&["replay", r], 0);
    cmd(&["init", b], 0);
    let j: Value = serde_json::from_str(&cmd(&["evidence", b, r], 0)).unwrap();
    let id = j["id"].as_str().unwrap();
    cmd(&["evidence", b, r], 0);
    cmd(&["baseline", b, "one", id], 0);
    cmd(&["baseline", b, "one", id], 2);
    cmd(&["restore", b, "one"], 0);
    cmd(&["history", b], 0);
    cmd(&["trends", b], 0);
    fs::write(t, "1..2\nok 1 private\nok 2 expected").unwrap();
    fs::write(o, cmd(&["ingest", "tap", t], 0)).unwrap();
    cmd(&["report", s, o], 0);
    fs::write(x, cmd(&["export", o], 0)).unwrap();
    cmd(&["ingest", "junit", x], 0);
    cmd(&["compare", o, o], 0);
    fs::write(l, "SF:x\nDA:1,2").unwrap();
    cmd(&["coverage", l], 0);
    fs::write(t, r#"{"runs":[{"results":[]}]}"#).unwrap();
    cmd(&["ingest", "sarif", t], 0);
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn inherited_socket_pair() {
    use std::io::Read;
    use std::os::{fd::OwnedFd, unix::net::UnixStream};
    let (mut client, server) = UnixStream::pair().unwrap();
    let mut proc = Command::new(BIN)
        .stdin(OwnedFd::from(server.try_clone().unwrap()))
        .stdout(OwnedFd::from(server))
        .spawn()
        .unwrap();
    client.write_all(b"{\"op\":\"ping\"}\n").unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let mut msg = String::new();
    client.read_to_string(&mut msg).unwrap();
    assert!(proc.wait().unwrap().success());
    assert!(msg.contains("hanaden-utcrs"))
}
#[test]
fn guards() {
    let d = dir("guards");
    let p = d.to_str().unwrap();
    fs::write(d.join("utcrs.sock"), "reserved").unwrap();
    cmd(&["serve", p], 2);
    cmd(&["request", p, "{}"], 2);
    let a = d.join("old");
    let b = d.join("new");
    fs::write(&a, r#"[{"id":"one","status":"pass"}]"#).unwrap();
    fs::write(&b, "[]").unwrap();
    cmd(&["compare", a.to_str().unwrap(), b.to_str().unwrap()], 1);
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn publisher() {
    let p = dir("pub");
    let s = p.join("s");
    let o = p.join("o");
    fs::write(&s, r#"{"id":"external","tests":[{"id":"test"}]}"#).unwrap();
    fs::write(&o, r#"[{"id":"test","status":"pass"}]"#).unwrap();
    cmd(
        &[
            "publish",
            s.to_str().unwrap(),
            o.to_str().unwrap(),
            p.to_str().unwrap(),
        ],
        0,
    );
    assert!(
        fs::read_to_string(p.join("report.json"))
            .unwrap()
            .contains("external")
    );
    fs::remove_dir_all(p).unwrap()
}
