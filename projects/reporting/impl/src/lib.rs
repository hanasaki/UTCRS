// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use model::*;
pub use reporting_api::*;
pub fn report(root: &Suite, obs: &[Observation]) -> anyhow::Result<Report> {
    let inv = inventory::discover(root)?;
    let mut seen = Attempts::new();
    for o in obs {
        seen.entry(o.id.clone()).or_default().push(o.clone())
    }
    let mut r = suite::fold(root, &seen);
    r.unexpected = seen
        .into_keys()
        .filter(|id| !inv.contains_key(id))
        .collect();
    r.ok &= r.unexpected.is_empty();
    Ok(r)
}
pub fn junit(obs: &[Observation]) -> String {
    fn esc(s: &str) -> String {
        s.chars()
            .filter(|c| !c.is_control())
            .collect::<String>()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
    let mut s = format!("<testsuite name=\"UTCRS\" tests=\"{}\">", obs.len());
    for o in obs {
        s += &format!(
            "<testcase name=\"{}\" time=\"{}\">",
            esc(&o.id),
            o.ms as f64 / 1000.
        );
        s += match o.status {
            Status::Pass => "",
            Status::Skip => "<skipped/>",
            Status::Fail => "<failure/>",
            _ => "<error/>",
        };
        s += &format!("<system-out>{}</system-out></testcase>", esc(&o.output));
    }
    s + "</testsuite>"
}
use serde_json::{Value, json};
pub struct Publication<'a> {
    pub suite: &'a Suite,
    pub observations: &'a [Observation],
    pub baseline: &'a [Observation],
    pub metrics: &'a coverage::Coverage,
    pub context: Value,
}
impl Publication<'_> {
    pub fn data(&self) -> anyhow::Result<Value> {
        Ok(
            json!({"suite":self.suite,"rollup":report(self.suite,self.observations)?,"observations":self.observations,"delta":regression::compare(self.baseline,self.observations),"metrics":coverage::summary(self.metrics),"context":self.context}),
        )
    }
    pub fn html(&self) -> anyhow::Result<String> {
        Ok(Self::render(&self.data()?))
    }
    fn render(snapshot: &Value) -> String {
        let data = snapshot.to_string().replace('<', "\\u003c");
        include_str!("../templates/index.html")
            .replace("/*STYLE*/", include_str!("../templates/style.css"))
            .replace("/*VIEW*/", include_str!("../templates/viewer.js"))
            .replace("/*DATA*/", &data)
    }
    /// Render one snapshot for all consumers, including the CLI quality gate.
    pub fn write_report(&self, dir: &std::path::Path) -> anyhow::Result<Value> {
        use std::fs;
        let mut data = self.data()?;
        fs::create_dir_all(dir)?;
        fs::write(dir.join("report.json"), data.to_string())?;
        fs::write(dir.join("junit.xml"), junit(self.observations))?;
        fs::write(dir.join("index.html"), Self::render(&data))?;
        macro_rules! assets {
            ($($file:literal),+) => {
                $(fs::write(dir.join($file), include_bytes!(concat!("../assets/", $file)))?;)+
            };
        }
        assets!(
            "mermaid.min.js",
            "marked.min.js",
            "purify.min.js",
            "mermaid-LICENSE.txt",
            "marked-LICENSE.txt",
            "dompurify-LICENSE.txt"
        );
        Ok(data["rollup"].take())
    }
}
impl Publisher for Publication<'_> {
    fn publish(&self, dir: &std::path::Path) -> anyhow::Result<()> {
        self.write_report(dir).map(drop)
    }
}
