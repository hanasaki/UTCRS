// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
mod service;
const FRAME: u64 = 8 * 1024 * 1024;
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);
use anyhow::{Context, Result, bail, ensure};
use sdk::{
    model::*,
    storage::{Archive, Db},
    *,
};
use serde_json::{Value, from_str, json, to_value};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::Path,
    process::ExitCode,
};
fn read(p: &str) -> Result<String> {
    Ok(fs::read_to_string(p)?)
}
fn inspect(s: &str) -> Result<Report> {
    let (root, v) = evidence::replay(s)?;
    reporting::report(&root, &v)
}
fn dispatch(q: &Value) -> Result<Value> {
    ensure!(
        schema::ROUTES.contains(&q["op"].as_str().context("op")?),
        "unknown route"
    );
    Ok(match q["op"].as_str().context("op")? {
        "ping" => json!({"name":"hanaden-utcrs","version":env!("CARGO_PKG_VERSION")}),
        "run" => {
            let s: Suite = serde_json::from_value(q["suite"].clone())?;
            let mut events = vec![];
            let obs = execution::run(&s, execution::jail, |e| {
                events.push(e.clone());
                Ok(())
            })?;
            json!({"report":reporting::report(&s,&obs)?,"events":events})
        }
        "report" => to_value(reporting::report(
            &serde_json::from_value(q["suite"].clone())?,
            &serde_json::from_value::<Vec<Observation>>(q["observations"].clone())?,
        )?)?,
        "validate" => {
            schema::validate(&serde_json::from_value(q["event"].clone())?)?;
            json!(true)
        }
        "coverage" => coverage::summary(&coverage::parse(q["data"].as_str().context("data")?)?),
        "ingest" => to_value(adapter::decode(
            q["format"].as_str().context("format")?,
            q["data"].as_str().context("data")?,
        )?)?,
        "replay" => to_value(inspect(q["data"].as_str().context("data")?)?)?,
        _ => bail!("unsupported op"),
    })
}
fn channel(mut r: impl BufRead, mut w: impl Write, network: bool) -> Result<()> {
    loop {
        let mut line = String::new();
        let n = r.by_ref().take(FRAME + 1).read_line(&mut line)?;
        if n == 0 {
            return Ok(());
        }
        ensure!(n as u64 <= FRAME, "frame limit");
        ensure!(!network || line.ends_with('\n'), "TCP requires LF");
        let q = from_str::<Value>(&line);
        let id = q.as_ref().ok().map(|x| x["id"].clone());
        let reply = match q.map_err(anyhow::Error::from).and_then(|q| {
            if network {
                ensure!(
                    matches!(
                        q["op"].as_str(),
                        Some("ping" | "report" | "validate" | "coverage" | "ingest" | "replay")
                    ),
                    "operation denied"
                );
            }
            dispatch(&q)
        }) {
            Ok(v) => json!({"id":id,"result":v}),
            Err(e) => json!({"id":id,"error":e.to_string()}),
        };
        let payload = reply.to_string();
        ensure!(!network || (payload.len() as u64) < FRAME, "response limit");
        writeln!(w, "{payload}")?;
        w.flush()?
    }
}
fn check_private(dir: &Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let m = dir.symlink_metadata()?;
    // SAFETY: geteuid reads the caller's effective UID and accepts no arguments.
    ensure!(
        m.is_dir() && m.permissions().mode() & 0o077 == 0 && m.uid() == unsafe { libc::geteuid() },
        "private directory required"
    );
    Ok(())
}
const SERVICE_LOCK: &str = "service.lock";
fn private_lock(d: &Path, name: &str) -> Result<fs::File> {
    if name == SERVICE_LOCK && !d.exists() {
        fs::DirBuilder::new().mode(0o700).create(d)?
    }
    check_private(d)?;
    let lock = fs::File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(d.join(name))?;
    lock.try_lock()?;
    Ok(lock)
}
fn serve(dir: &str) -> Result<()> {
    let d = Path::new(dir);
    let _lock = private_lock(d, SERVICE_LOCK)?;
    let path = d.join("utcrs.sock");
    if path.exists() {
        use std::os::unix::fs::FileTypeExt;
        ensure!(
            path.symlink_metadata()?.file_type().is_socket(),
            "not a socket"
        );
        fs::remove_file(&path)?
    }
    let l = UnixListener::bind(path)?;
    for c in l.incoming() {
        let c = c?;
        let t = Some(TIMEOUT);
        c.set_read_timeout(t)?;
        c.set_write_timeout(t)?;
        if let Err(e) = channel(BufReader::new(&c), &c, false) {
            tracing::warn!(error=%e)
        }
    }
    Ok(())
}
fn cli(a: &[String]) -> Result<bool> {
    let arg = |i: usize| a.get(i).map(String::as_str).context("missing argument");
    let text = |i| read(arg(i)?);
    let suite = |i| -> Result<Suite> { Ok(from_str(&text(i)?)?) };
    let observations = |i| -> Result<Vec<Observation>> { Ok(from_str(&text(i)?)?) };
    let metrics = |start| -> Result<coverage::Coverage> {
        let mut result = coverage::Coverage::default();
        for file in a.iter().skip(start) {
            result.add(coverage::parse(&read(file)?)?);
        }
        Ok(result)
    };
    let mut ok = true;
    let v = match a.first().map(String::as_str).unwrap_or("pipe") {
        "help" | "--help" => {
            print!(
                "{}\n{}",
                include_str!("../commands.md"),
                include_str!("../service.md")
            );
            return Ok(true);
        }
        "doctor" | "--version" => dispatch(&json!({"op":"ping"}))?,
        "pipe" => {
            channel(io::stdin().lock(), io::stdout().lock(), false)?;
            return Ok(true);
        }
        "daemon" => service::daemon(arg(1)?, Path::new(arg(2)?))?,
        "client" => service::client(Path::new(arg(1)?), arg(2)?)?,
        "service" | "_worker" => {
            let child = a[0] == "_worker";
            if let Err(e) = service::serve(Path::new(arg(1)?), child) {
                if child {
                    println!("{}", json!({"error":e.to_string()}));
                }
                return Err(e);
            }
            return Ok(true);
        }
        "serve" => {
            serve(arg(1)?)?;
            return Ok(true);
        }
        "request" => {
            let mut c = UnixStream::connect(Path::new(arg(1)?).join("utcrs.sock"))?;
            writeln!(c, "{}", arg(2)?)?;
            let mut s = String::new();
            BufReader::new(c).read_line(&mut s)?;
            from_str(&s)?
        }
        "relay" => {
            relay::relay(io::stdin().lock(), io::stdout().lock())?;
            return Ok(true);
        }
        "publish" => {
            let kit = reporting::Publication {
                suite: &suite(1)?,
                observations: &observations(2)?,
                baseline: &a
                    .get(5)
                    .map(|_| observations(5))
                    .transpose()?
                    .unwrap_or_default(),
                metrics: &metrics(6)?,
                context: match a.get(4) {
                    Some(file) => from_str(&read(file)?)?,
                    None => json!({}),
                },
            };
            kit.write_report(Path::new(arg(3)?))?
        }
        "inventory" | "discover" => to_value(inventory::discover(&suite(1)?)?)?,
        "run" | "run-trusted" => {
            let s = suite(1)?;
            let mut f = fs::File::create_new(arg(2)?)?;
            let runner = if a[0] == "run" {
                execution::jail
            } else {
                execution::execute
            };
            let obs = execution::run(&s, runner, |e| {
                schema::validate(e)?;
                writeln!(f, "{}", json!(e))?;
                f.sync_data()?;
                Ok(())
            })?;
            to_value(reporting::report(&s, &obs)?)?
        }
        "replay" | "verify" => to_value(inspect(&text(1)?)?)?,
        "validate" => json!({"validated":evidence::parse(&text(1)?)?.len()}),
        "ingest" | "normalize" => {
            if arg(1)? == "sarif" {
                to_value(adapter::sarif(&text(2)?)?)?
            } else {
                to_value(adapter::decode(arg(1)?, &text(2)?)?)?
            }
        }
        "report" => to_value(reporting::report(&suite(1)?, &observations(2)?)?)?,
        "export" => {
            println!("{}", reporting::junit(&observations(1)?));
            return Ok(true);
        }
        "coverage" => {
            arg(1)?;
            coverage::summary(&metrics(1)?)
        }
        "compare" | "regression" => {
            let d = regression::compare(&observations(1)?, &observations(2)?);
            ok = d.removed.is_empty() && d.regressed.is_empty();
            to_value(d)?
        }
        "init" | "history" | "evidence" | "baseline" | "restore" | "trends" => {
            let db = Db::open(arg(1)?)?;
            match a[0].as_str() {
                "evidence" => {
                    let s = text(2)?;
                    let r = inspect(&s)?;
                    let id = evidence::parse(&s)?[0].run_id.clone();
                    db.save(&id, &s)?;
                    json!({"id":id,"ok":r.ok,"sha256":evidence::digest(s.as_bytes())})
                }
                "baseline" => {
                    ensure!(inspect(&db.load(arg(3)?)?)?.ok, "failed baseline");
                    db.promote(arg(2)?, arg(3)?)?;
                    json!(arg(2)?)
                }
                "restore" => to_value(inspect(&db.baseline(arg(2)?)?)?)?,
                "trends" => to_value(
                    db.list()?
                        .iter()
                        .map(|id| Ok(json!({"id":id,"report":inspect(&db.load(id)?)?})))
                        .collect::<Result<Vec<_>>>()?,
                )?,
                _ => json!(db.list()?),
            }
        }
        _ => bail!("unknown command"),
    };
    println!("{v}");
    Ok(ok && v.get("ok") != Some(&Value::Bool(false)) && v.get("error").is_none())
}
fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .json()
        .with_max_level(if std::env::var_os("UTCRS_TRACE").is_some() {
            tracing::Level::INFO
        } else {
            tracing::Level::WARN
        })
        .init();
    match cli(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{}", json!({"error":e.to_string()}));
            ExitCode::from(2)
        }
    }
}
