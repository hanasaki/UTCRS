// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Result, ensure};
use serde_json::{Value, json};
fn main() -> Result<()> {
    let p = std::process::Command::new("cargo")
        .args(["metadata", "--format-version=1", "--no-deps", "--frozen"])
        .output()?;
    ensure!(p.status.success(), "metadata");
    let data: Value = serde_json::from_slice(&p.stdout)?;
    let mut list = vec![];
    for x in data["packages"].as_array().unwrap() {
        let name = x["name"].as_str().unwrap();
        let deps: Vec<_> = x["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["name"].as_str().unwrap())
            .collect();
        ensure!(
            name.starts_with("hanaden-utcrs")
                && x["version"] == env!("CARGO_PKG_VERSION")
                && !deps.iter().any(|n| n.contains("praxis")),
            "boundary"
        );
        let kind = if name.ends_with("-api") {
            "Contract"
        } else if name == "hanaden-utcrs" {
            "SDK"
        } else if name.ends_with("-cli") {
            "Binary"
        } else if name.ends_with("-xtask") {
            "Engineering"
        } else {
            "Provider"
        };
        list.push(json!({"name":name,"kind":kind,"dependencies":deps,"version":x["version"]}));
    }
    list.sort_by_key(|v| v["name"].to_string());
    println!("{}", json!(list));
    Ok(())
}
