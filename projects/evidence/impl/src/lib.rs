// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Result, ensure};
pub use evidence_api::*;
use model::*;
use sha2::{Digest, Sha256};
pub fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn parse(raw: &str) -> Result<Vec<Event>> {
    raw.lines()
        .map(|l| {
            let e = serde_json::from_str(l)?;
            schema::validate(&e)?;
            Ok(e)
        })
        .collect()
}
pub fn replay(raw: &str) -> Result<Replay> {
    let v = parse(raw)?;
    ensure!(
        v.len() >= 2 && v[0].event_type == "RUN_START" && v.last().unwrap().event_type == "RUN_END",
        "incomplete stream"
    );
    let mut active = std::collections::BTreeSet::new();
    let mut out = vec![];
    let mut state = "Idle";
    for e in &v {
        state = schema::transition(state, &e.event_type)
            .ok_or_else(|| anyhow::anyhow!("illegal transition"))?;
        ensure!(e.run_id == v[0].run_id, "mixed run")
    }
    ensure!(state == "Closed", "unfinished");
    for e in &v[1..v.len() - 1] {
        let id = e.test_id.as_deref().unwrap_or_default();
        match e.event_type.as_str() {
            "TEST_START" => ensure!(active.insert(id), "duplicate start"),
            "TEST_END" => {
                ensure!(active.remove(id), "orphan");
                let o: Observation = serde_json::from_value(e.payload.clone())?;
                ensure!(o.id == id, "wrong id");
                out.push(o)
            }
            "LOG_EVENT" | "HEARTBEAT" => ensure!(active.contains(id), "orphan log"),
            "RUN_START" | "RUN_END" => anyhow::bail!("nested run"),
            _ => (),
        }
    }
    ensure!(
        active.is_empty() && v.last().unwrap().payload["count"] == out.len(),
        "incomplete"
    );
    Ok((serde_json::from_value(v[0].payload["suite"].clone())?, out))
}
