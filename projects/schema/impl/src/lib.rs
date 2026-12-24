// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Result, ensure};
pub use schema_api::*;
pub fn validate(e: &model::Event) -> Result<()> {
    ensure!(
        [VERSION, "urn:utcrs:schema:envelope:v1.0.0"].contains(&e.schema_version.as_str()),
        "version"
    );
    ensure!(
        e.timestamp_zulu.ends_with('Z')
            && chrono::DateTime::parse_from_rfc3339(&e.timestamp_zulu).is_ok(),
        "timestamp"
    );
    ensure!(
        e.payload.is_object() && !e.run_id.trim().is_empty(),
        "payload or run"
    );
    let kind = e.event_type.as_str();
    ensure!(
        transition("Idle", kind).is_some() || transition("Active", kind).is_some(),
        "event_type"
    );
    if TEST_EVENTS.contains(&kind) {
        ensure!(
            e.test_id.as_ref().is_some_and(|id| !id.trim().is_empty()),
            "test_id"
        );
    }
    Ok(())
}
include!(concat!(env!("OUT_DIR"), "/contract.rs"));
