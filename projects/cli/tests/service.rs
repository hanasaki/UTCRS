// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use serde_json::{Value, from_slice, json};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Output},
};
const BIN: &str = env!("CARGO_BIN_EXE_hanaden-utcrs");
struct Case(PathBuf);
impl Case {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("utcrs-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir.join("profile.toml"))
    }
    fn config(&self, address: &str, timeout: u64) {
        fs::write(
            &self.0,
            format!("mode='tcp'\nlisten='{address}'\nsession_ms={timeout}\n"),
        )
        .unwrap();
    }
    fn daemon(&self, action: &str) -> Output {
        Command::new(BIN)
            .args(["daemon", action])
            .arg(&self.0)
            .output()
            .unwrap()
    }
    fn ok(&self, action: &str) -> Value {
        let out = self.daemon(action);
        assert!(out.status.success(), "{action}: {out:?}");
        from_slice(&out.stdout).unwrap()
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = self.daemon("stop");
        let _ = fs::remove_dir_all(self.0.parent().unwrap());
    }
}
#[test]
fn profile_guards() {
    let t = Case::new("guards");
    t.config("0.0.0.0:0", 500);
    assert!(!t.daemon("start").status.success());
    t.config("127.0.0.1:0", 0);
    assert!(!t.daemon("start").status.success());
    let busy = TcpListener::bind("127.0.0.1:0").unwrap();
    t.config(&busy.local_addr().unwrap().to_string(), 500);
    assert!(!t.daemon("start").status.success());
    drop(busy);
    let dir = t.0.with_added_extension("run");
    fs::create_dir_all(&dir).unwrap();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!t.daemon("start").status.success());
}
#[test]
fn protected_lifecycle() {
    let t = Case::new("life");
    t.config("127.0.0.1:0", 500);
    let initial = t.ok("start");
    assert_eq!(initial, t.ok("status"));
    assert!(!t.daemon("start").status.success());
    t.config("127.0.0.1:1", 250);
    assert!(!t.daemon("reload").status.success());
    assert_eq!(initial, t.ok("status"));
    t.config("127.0.0.1:0", 250);
    assert_eq!(t.ok("reload")["session_ms"], 250);
    let _stalled = TcpStream::connect(initial["listen"].as_str().unwrap()).unwrap();
    t.ok("stop");
    assert!(!t.daemon("status").status.success());
}
#[test]
fn restricted_channel() {
    let t = Case::new("channel");
    t.config("127.0.0.1:0", 500);
    let status = t.ok("start");
    let addr = status["listen"].as_str().unwrap();
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(br#"{"op":"ping"}"#).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut msg = String::new();
    stream.read_to_string(&mut msg).unwrap();
    assert!(msg.is_empty(), "TCP requires LF");
    t.config(addr, 1000);
    for op in ["run", "stop", "ping"] {
        let out = Command::new(BIN)
            .arg("client")
            .arg(&t.0)
            .arg(json!({"op":op,"id":42}).to_string())
            .output()
            .unwrap();
        assert_eq!(out.status.success(), op == "ping", "{out:?}");
        let response: Value = from_slice(&out.stdout).unwrap();
        assert_eq!(response["id"], 42);
        assert_eq!(response.get("error").is_some(), op != "ping");
    }
    t.ok("stop");
}

#[test]
fn profile_pipe_accepts_eof() {
    use std::process::Stdio;
    let t = Case::new("pipe");
    fs::write(&t.0, "mode='pipe'").unwrap();
    let mut child = Command::new(BIN)
        .arg("service")
        .arg(&t.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(br#"{"op":"ping","id":7}"#)
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(from_slice::<Value>(&output.stdout).unwrap()["id"], 7);
    assert!(!t.daemon("start").status.success());
    fs::write(&t.0, "mode='pipe'\nunknown_setting=1\n").unwrap();
    assert!(
        !Command::new(BIN)
            .arg("service")
            .arg(&t.0)
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn stalled_session_yields_to_waiting_peer() {
    use std::time::Duration;
    let t = Case::new("yield");
    t.config("127.0.0.1:0", 250);
    let status = t.ok("start");
    let addr = status["listen"].as_str().unwrap();
    let mut slow = TcpStream::connect(addr).unwrap();
    slow.write_all(b"{").unwrap();
    let mut next = TcpStream::connect(addr).unwrap();
    next.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    next.write_all(b"invalid\n{\"op\":\"ping\",\"id\":2}\n")
        .unwrap();
    next.shutdown(std::net::Shutdown::Write).unwrap();
    let mut body = String::new();
    next.read_to_string(&mut body).unwrap();
    let replies: Vec<Value> = body
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(replies[0].get("error").is_some());
    assert_eq!(replies[1]["id"], 2);
    t.ok("stop");
}
