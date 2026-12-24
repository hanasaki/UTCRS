// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub use execution_api::*;
use model::*;
use serde_json::json;
use std::{
    io::Read,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
fn drain(mut r: impl Read + Send + 'static) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = r.by_ref().take(65536).read_to_end(&mut b);
        let _ = std::io::copy(&mut r, &mut std::io::sink());
        let _ = tx.send(b);
    });
    rx
}
pub fn execute(c: &Case) -> Observation {
    let mut o = Observation::new(&c.id, Status::Error);
    let Some((exe, args)) = c.argv.split_first() else {
        return o;
    };
    let t = Instant::now();
    let mut p = match Command::new(exe)
        .args(args)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(v) => v,
        Err(e) => {
            o.output = e.to_string();
            return o;
        }
    };
    let a = drain(p.stdout.take().unwrap());
    let b = drain(p.stderr.take().unwrap());
    loop {
        match p.try_wait() {
            Ok(Some(s)) => {
                o.exit = s.code();
                break;
            }
            Ok(None) if t.elapsed().as_millis() < c.timeout_ms as u128 => {
                std::thread::sleep(Duration::from_millis(2))
            }
            _ => {
                o.status = Status::Timeout;
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", "--", &format!("-{}", p.id())])
                    .status();
                let _ = p.kill();
                let _ = p.wait();
                break;
            }
        }
    }
    for pipe in [a, b] {
        let Ok(bytes) = pipe.recv_timeout(Duration::from_millis(150)) else {
            return o;
        };
        o.output.push_str(&String::from_utf8_lossy(&bytes))
    }
    o.ms = t.elapsed().as_millis() as u64;
    if let Some(code) = o.exit {
        o.status = if code == c.exit && o.output.contains(&c.contains) {
            Status::Pass
        } else {
            Status::Fail
        }
    }
    o
}
pub fn run(
    s: &Suite,
    runner: Runner,
    mut send: impl FnMut(&Event) -> anyhow::Result<()>,
) -> anyhow::Result<Vec<Observation>> {
    let inv = inventory::discover(s)?;
    let id = uuid::Uuid::now_v7().to_string();
    let mut out = vec![];
    send(&listener::event(&id, "RUN_START", None, json!({"suite":s})))?;
    for c in inv.values() {
        send(&listener::event(&id, "TEST_START", Some(&c.id), json!({})))?;
        let o = runner(c);
        send(&listener::event(&id, "TEST_END", Some(&c.id), json!(o)))?;
        out.push(o)
    }
    send(&listener::event(
        &id,
        "RUN_END",
        None,
        json!({"count":out.len()}),
    ))?;
    Ok(out)
}
pub fn jail(c: &Case) -> Observation {
    let mut x = c.clone();
    x.argv = [
        "/usr/bin/unshare",
        "-Urn",
        "/usr/bin/bwrap",
        "--unshare-user",
        "--unshare-pid",
        "--unshare-ipc",
        "--unshare-uts",
        "--die-with-parent",
        "--new-session",
        "--clearenv",
        "--setenv",
        "PATH",
        "/usr/bin:/bin",
        "--ro-bind",
        "/usr",
        "/usr",
        "--symlink",
        "usr/lib",
        "lib",
        "--symlink",
        "usr/lib64",
        "lib64",
        "--symlink",
        "usr/bin",
        "bin",
        "--proc",
        "/proc",
        "--dev",
        "/dev",
        "--tmpfs",
        "/tmp",
        "--chdir",
        "/tmp",
        "--",
        "/bin/sh",
        "-c",
        "printf 'UTCRS_READY\\n'; exec \"$@\"",
        "sh",
    ]
    .into_iter()
    .map(String::from)
    .chain(c.argv.clone())
    .collect();
    let mut o = execute(&x);
    if let Some(s) = o.output.strip_prefix("UTCRS_READY\n") {
        o.output = s.to_owned();
        if o.status == Status::Pass && !o.output.contains(&c.contains) {
            o.status = Status::Fail
        }
    } else if o.status != Status::Timeout {
        o.status = Status::Error
    }
    o
}
