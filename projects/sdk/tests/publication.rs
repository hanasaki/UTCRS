// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{coverage, reporting::Publication};
use serde_json::json;

#[test]
fn missing_expected_case_blocks_publication_gate() {
    let suite =
        serde_json::from_value(json!({"id":"root","tests":[{"id":"a"},{"id":"b"}]})).unwrap();
    let results: Vec<_> =
        serde_json::from_value(json!([{"id":"a","status":"pass"},{"id":"b","status":"pass"}]))
            .unwrap();
    let metrics = coverage::Coverage::default();
    let dir = std::env::temp_dir().join(format!("utcrs-report-{}", std::process::id()));
    for size in [1, 2] {
        let publication = Publication {
            suite: &suite,
            observations: &results[..size],
            baseline: &[],
            metrics: &metrics,
            context: json!({}),
        };
        let summary = publication.write_report(&dir).unwrap();
        assert_eq!(summary["ok"], size == 2);
        let data = std::fs::read_to_string(dir.join("report.json")).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&data).unwrap()["rollup"],
            summary
        );
        assert!(
            std::fs::read_to_string(dir.join("index.html"))
                .unwrap()
                .contains(&data)
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
