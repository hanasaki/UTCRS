// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
//! Harvesting candidate: profile-driven service lifecycle and local control.
use super::{FRAME, SERVICE_LOCK, TIMEOUT, channel, private_lock};
use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::Path,
    process::{self, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

const IDLE: Duration = Duration::from_millis(10);
const CONTROL_TIMEOUT: Duration = TIMEOUT.saturating_mul(3);

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase", deny_unknown_fields)]
enum Profile {
    Pipe {},
    Tcp { listen: SocketAddr, session_ms: u64 },
}
impl Profile {
    fn load(path: &Path) -> Result<Self> {
        let profile = toml::from_str(&fs::read_to_string(path)?)?;
        if let Self::Tcp { listen, session_ms } = profile {
            ensure!(listen.ip().is_loopback(), "loopback required");
            ensure!(
                session_ms > 0 && Duration::from_millis(session_ms) <= TIMEOUT,
                "invalid session budget"
            );
        }
        Ok(profile)
    }
    fn tcp(self) -> Result<(SocketAddr, u64)> {
        match self {
            Self::Tcp { listen, session_ms } => Ok((listen, session_ms)),
            Self::Pipe {} => bail!("TCP profile required"),
        }
    }
}

fn receive(input: impl Read) -> Result<Value> {
    let mut line = String::new();
    BufReader::new(input.take(FRAME)).read_line(&mut line)?;
    ensure!(line.ends_with('\n'), "missing or incomplete reply");
    Ok(serde_json::from_str(&line)?)
}

pub fn client(path: &Path, request: &str) -> Result<Value> {
    let (addr, ms) = Profile::load(path)?.tcp()?;
    let timeout = Duration::from_millis(ms);
    let mut socket = TcpStream::connect_timeout(&addr, timeout)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.set_write_timeout(Some(timeout))?;
    let request: Value = serde_json::from_str(request)?;
    writeln!(socket, "{request}")?;
    receive(socket)
}

pub fn daemon(action: &str, path: &Path) -> Result<Value> {
    match action {
        "start" => {
            let (parent, child) = UnixStream::pair()?;
            parent.set_read_timeout(Some(TIMEOUT))?;
            let mut worker = Command::new(std::env::current_exe()?)
                .arg("_worker")
                .arg(path)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(OwnedFd::from(child))
                .spawn()?;
            let ready = receive(parent);
            if !matches!(&ready, Ok(v) if v.get("error").is_none()) {
                let _ = worker.kill();
                worker.wait()?;
            }
            ready
        }
        "status" | "stop" | "reload" => {
            let dir = path.with_added_extension("run");
            let _client = private_lock(&dir, "client.lock")?;
            let service = fs::File::open(dir.join(SERVICE_LOCK))?;
            match service.try_lock() {
                Err(fs::TryLockError::WouldBlock) => (),
                Err(e) => return Err(e.into()),
                Ok(()) => bail!("service offline"),
            }
            let instance = fs::read_to_string(dir.join("instance"))?;
            let id = uuid::Uuid::now_v7().to_string();
            let reply = dir.join("reply");
            atomic(
                &dir.join("request"),
                &json!({"id":id,"instance":instance,"action":action}),
            )?;
            let deadline = std::time::Instant::now() + CONTROL_TIMEOUT;
            while std::time::Instant::now() < deadline {
                if let Ok(raw) = fs::read(&reply) {
                    let mut v: Value = serde_json::from_slice(&raw)?;
                    if v["id"] == id {
                        fs::remove_file(reply)?;
                        return Ok(v["result"].take());
                    }
                }
                thread::sleep(IDLE);
            }
            bail!("control timeout")
        }
        _ => bail!("use start, status, reload or stop"),
    }
}

fn atomic(path: &Path, data: &Value) -> Result<()> {
    let tmp = path.with_added_extension("tmp");
    fs::write(&tmp, data.to_string())?;
    Ok(fs::rename(tmp, path)?)
}

// A peer sending one byte at a time must still yield the serial listener.
fn session(c: TcpStream, ms: u64) -> Result<()> {
    thread::scope(|scope| {
        let (done, wait) = mpsc::channel::<()>();
        let socket = &c;
        scope.spawn(move || {
            if matches!(
                wait.recv_timeout(Duration::from_millis(ms)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                let _ = socket.shutdown(Shutdown::Both);
            }
        });
        let result = channel(BufReader::new(&c), &c, true);
        drop(done);
        result
    })
}

pub fn serve(path: &Path, background: bool) -> Result<()> {
    let profile = Profile::load(path)?;
    if !background && matches!(profile, Profile::Pipe {}) {
        return channel(io::stdin().lock(), io::stdout().lock(), false);
    }
    let (address, mut ms) = profile.tcp()?;
    if background {
        // SAFETY: setsid takes no pointers. This freshly spawned child has no worker threads.
        ensure!(unsafe { libc::setsid() } >= 0, "session creation failed");
    }
    let dir = path.with_added_extension("run");
    let _lock = private_lock(&dir, SERVICE_LOCK)?;
    let request = dir.join("request");
    let reply = dir.join("reply");
    let instance = uuid::Uuid::now_v7().to_string();
    fs::write(dir.join("instance"), &instance)?;
    let data = TcpListener::bind(address)?;
    data.set_nonblocking(true)?;
    let bound = data.local_addr()?;
    let status = |budget: u64| json!({"pid":process::id(),"listen":bound,"session_ms":budget});
    writeln!(io::stdout(), "{}", status(ms))?;
    loop {
        if request.try_exists()? {
            let raw = fs::read(&request)?;
            fs::remove_file(&request)?;
            let Ok(q) = serde_json::from_slice::<Value>(&raw) else {
                continue;
            };
            if q["instance"] != instance {
                continue;
            }
            let respond = |result: Value| atomic(&reply, &json!({"id":q["id"],"result":result}));
            match q["action"].as_str() {
                Some("stop") => {
                    drop(data);
                    return respond(json!({"stopped":true}));
                }
                Some("reload") => match Profile::load(path).and_then(Profile::tcp) {
                    Ok((a, new_ms)) if a == address => {
                        ms = new_ms;
                        respond(status(ms))?;
                    }
                    _ => respond(json!({"error":"invalid profile or changed endpoint"}))?,
                },
                Some("status") => respond(status(ms))?,
                _ => respond(json!({"error":"unknown control command"}))?,
            }
            continue;
        }
        match data.accept() {
            Ok((c, _)) => {
                if let Err(e) = session(c, ms) {
                    tracing::warn!(error=%e)
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(IDLE),
            Err(e) => return Err(e.into()),
        }
    }
}
