// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Suite {
    pub id: String,
    #[serde(default)]
    pub tests: Vec<Case>,
    #[serde(default)]
    pub suites: Vec<Suite>,
}
impl Suite {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            ..Default::default()
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub id: String,
    #[serde(default)]
    pub argv: Vec<String>,
    #[serde(default)]
    pub exit: i32,
    #[serde(default)]
    pub contains: String,
    #[serde(default = "timeout")]
    pub timeout_ms: u64,
}
fn timeout() -> u64 {
    30000
}
impl Case {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            argv: vec![],
            exit: 0,
            contains: String::new(),
            timeout_ms: timeout(),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    Skip,
    Timeout,
    Error,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub status: Status,
    #[serde(default)]
    pub exit: Option<i32>,
    #[serde(default)]
    pub ms: u64,
    #[serde(default)]
    pub output: String,
}
impl Observation {
    pub fn new(id: &str, status: Status) -> Self {
        Self {
            id: id.into(),
            status,
            exit: None,
            ms: 0,
            output: String::new(),
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub expected: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub timeouts: usize,
    pub attempts: usize,
    pub work_ms: u64,
    pub missing: Vec<String>,
    pub unexpected: Vec<String>,
    pub repeated: Vec<String>,
    pub flaky: Vec<String>,
    pub ok: bool,
    pub children: Vec<Report>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub event_type: String,
    pub schema_version: String,
    pub timestamp_zulu: String,
    pub run_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
    pub payload: serde_json::Value,
}
