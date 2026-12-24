// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
pub use listener_api::*;
use opentelemetry::trace::TraceContextExt;
pub fn event(
    run: &str,
    kind: &str,
    test: Option<&str>,
    payload: serde_json::Value,
) -> model::Event {
    let ctx = opentelemetry::Context::current();
    tracing::info!(run,kind,test,trace_id=%ctx.span().span_context().trace_id());
    model::Event {
        event_type: kind.into(),
        schema_version: "urn:utcrs:schema:envelope:v1.1.0".into(),
        timestamp_zulu: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
        run_id: run.into(),
        test_id: test.map(String::from),
        payload,
    }
}
