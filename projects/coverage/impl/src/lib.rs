// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Context, Result, ensure};
pub use coverage_api::*;
pub fn parse(s: &str) -> Result<Coverage> {
    let mut c = Coverage::default();
    if s.trim_start().starts_with('<') {
        let doc = roxmltree::Document::parse(s)?;
        for n in doc.descendants().filter(|n| n.has_tag_name("line")) {
            let parent = n
                .ancestors()
                .find_map(|a| {
                    a.attribute("filename").or_else(|| {
                        a.has_tag_name("sourcefile")
                            .then(|| a.attribute("name"))
                            .flatten()
                    })
                })
                .context("source")?;
            let pkg = n
                .ancestors()
                .find(|a| a.has_tag_name("package"))
                .and_then(|a| a.attribute("name"))
                .unwrap_or("");
            let line = n
                .attribute("number")
                .or_else(|| n.attribute("nr"))
                .context("line")?
                .parse::<u32>()?;
            let hits = n
                .attribute("hits")
                .or_else(|| n.attribute("ci"))
                .context("hits")?
                .parse::<u64>()?;
            *c.lines.entry(format!("{pkg}/{parent}:{line}")).or_default() |= hits > 0;
        }
    } else {
        let mut file = "";
        for l in s.lines() {
            if let Some(p) = l.strip_prefix("SF:") {
                file = p;
                continue;
            }
            if l == "end_of_record" {
                file = "";
                continue;
            }
            let Some((k, v)) = l.split_once(':') else {
                continue;
            };
            let f: Vec<_> = v.split(',').collect();
            if !matches!(k, "DA" | "BRDA" | "FNDA") {
                continue;
            }
            ensure!(!file.is_empty() && f.len() >= 2, "LCOV");
            match k {
                "DA" => {
                    *c.lines
                        .entry(format!("{}:{}", file, f[0].parse::<u64>()?))
                        .or_default() |= f[1].parse::<u64>()? > 0
                }
                "BRDA" => {
                    ensure!(f.len() == 4, "branch");
                    *c.branches
                        .entry(format!("{}:{}", file, f[..3].join(",")))
                        .or_default() |= f[3] != "-" && f[3].parse::<u64>()? > 0
                }
                _ => {
                    *c.functions
                        .entry(format!("{}:{}", file, f[1..].join(",")))
                        .or_default() |= f[0].parse::<u64>()? > 0
                }
            }
        }
    }
    ensure!(!c.lines.is_empty(), "no line metrics");
    Ok(c)
}
pub fn summary(c: &Coverage) -> serde_json::Value {
    let mut v = serde_json::json!({});
    for (k, m) in [
        ("lines", &c.lines),
        ("branches", &c.branches),
        ("functions", &c.functions),
    ] {
        let hits = m.values().filter(|&&x| x).count();
        v[k] = serde_json::json!({"covered":hits,"total":m.len(),"percent":(!m.is_empty()).then(||hits as f64*100./m.len() as f64)})
    }
    v
}
