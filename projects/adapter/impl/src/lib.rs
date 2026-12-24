// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub use adapter_api::*;
use anyhow::{Context, Result, ensure};
use model::*;
use serde_json::Value;
fn status(s: &str) -> Result<Status> {
    Ok(match s.to_ascii_lowercase().as_str() {
        "ok" | "pass" | "passed" | "success" => Status::Pass,
        "fail" | "failed" | "failure" => Status::Fail,
        "ignored" | "skip" | "skipped" | "notexecuted" => Status::Skip,
        "timeout" => Status::Timeout,
        "error" | "aborted" => Status::Error,
        _ => anyhow::bail!("unknown outcome {s}"),
    })
}
pub fn decode(fmt: &str, s: &str) -> Result<Vec<Observation>> {
    let mut v = vec![];
    match fmt {
        "junit" | "trx" => {
            let d = roxmltree::Document::parse(s)?;
            for n in d
                .descendants()
                .filter(|n| n.has_tag_name("testcase") || n.has_tag_name("UnitTestResult"))
            {
                let name = n
                    .attribute("name")
                    .or_else(|| n.attribute("testName"))
                    .context("test name")?;
                let id = n
                    .attribute("classname")
                    .map_or(name.into(), |x| format!("{x}::{name}"));
                let st = if n.has_tag_name("UnitTestResult") {
                    status(n.attribute("outcome").context("outcome")?)?
                } else if n.children().any(|x| x.has_tag_name("error")) {
                    Status::Error
                } else if n.children().any(|x| x.has_tag_name("failure")) {
                    Status::Fail
                } else if n.children().any(|x| x.has_tag_name("skipped")) {
                    Status::Skip
                } else {
                    Status::Pass
                };
                let mut o = Observation::new(&id, st);
                if let Some(t) = n.attribute("time") {
                    o.ms = (t.parse::<f64>()? * 1000.).round() as u64
                }
                v.push(o)
            }
        }
        "tap" | "bats" => {
            let mut plan = None;
            for l in s.lines() {
                if let Some(p) = l.strip_prefix("1..") {
                    ensure!(plan.is_none(), "duplicate plan");
                    plan = Some(
                        p.split_whitespace()
                            .next()
                            .context("plan")?
                            .parse::<usize>()?,
                    );
                    continue;
                }
                ensure!(!l.starts_with("Bail out!"), "bailout");
                let (mut st, name) = if let Some(x) = l.strip_prefix("not ok ") {
                    (Status::Fail, x)
                } else if let Some(x) = l.strip_prefix("ok ") {
                    (Status::Pass, x)
                } else {
                    continue;
                };
                let (id, d) = name.split_once('#').unwrap_or((name, ""));
                if d.trim().to_lowercase().starts_with("skip") {
                    st = Status::Skip
                }
                let id = id
                    .split_once(' ')
                    .filter(|(x, _)| x.parse::<usize>().is_ok())
                    .map_or(id, |(_, b)| b.trim_start_matches("- "));
                v.push(Observation::new(id.trim(), st))
            }
            ensure!(plan == Some(v.len()), "TAP plan mismatch")
        }
        "cargo" => {
            for l in s.lines() {
                if let Some((id, x)) = l.strip_prefix("test ").and_then(|x| x.rsplit_once(" ... "))
                {
                    v.push(Observation::new(
                        id,
                        status(x.split_whitespace().next().context("cargo")?)?,
                    ))
                }
            }
        }
        "ndjson" | "legacy" | "go" => {
            for l in s.lines() {
                let o: Value = serde_json::from_str(l)?;
                if fmt == "go" {
                    if let (Some(id), Some(x @ ("pass" | "skip" | "fail"))) =
                        (o["Test"].as_str(), o["Action"].as_str())
                    {
                        v.push(Observation::new(id, status(x)?))
                    }
                    continue;
                }
                if o.get("event_type").is_some() && o["event_type"] != "TEST_END" {
                    continue;
                }
                let p = o.get("payload").unwrap_or(&o);
                let id = o["test_id"]
                    .as_str()
                    .or_else(|| p["id"].as_str())
                    .context("id")?;
                let x = p["status"]
                    .as_str()
                    .or_else(|| p["outcome"].as_str())
                    .context("status")?;
                v.push(Observation::new(id, status(x)?))
            }
        }
        _ => anyhow::bail!("unknown format {fmt}"),
    }
    ensure!(
        !v.is_empty() && v.iter().all(|x| !x.id.trim().is_empty()),
        "no named tests"
    );
    Ok(v)
}
pub fn sarif(s: &str) -> Result<Vec<Value>> {
    let d: Value = serde_json::from_str(s)?;
    let mut out = vec![];
    for r in d["runs"].as_array().context("runs")? {
        out.extend_from_slice(r["results"].as_array().context("results")?)
    }
    Ok(out)
}
