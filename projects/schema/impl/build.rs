// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use std::{collections::BTreeMap, env, fs};
fn main() {
    let dir = env::var("OUT_DIR").unwrap();
    let path = "contract.md";
    println!("cargo:rerun-if-changed={path}");
    let text = fs::read_to_string(path).unwrap();
    let mut edges = BTreeMap::new();
    let mut routes = vec![];
    let mut tests = vec![];
    let mut sql = String::from("PRAGMA foreign_keys=ON;");
    let mut table = "";
    let mut columns = vec![];
    let mut parent = "";
    let mut key = "";
    for block in text.split("```mermaid\n").skip(1) {
        let mut lines = block.split("```").next().unwrap().lines().map(str::trim);
        let kind = lines.next().unwrap();
        for l in lines {
            match kind {
                "stateDiagram-v2" => {
                    if let Some((pair, event)) = l.split_once(" : ") {
                        let (a, b) = pair.split_once(" --> ").unwrap();
                        assert!(edges.insert((a, event), b).is_none())
                    }
                }
                "sequenceDiagram" => {
                    if let Some(x) = l.strip_prefix("Runner->>Listener: ") {
                        tests.push(x)
                    }
                }
                "flowchart TD" => {
                    if let Some(x) = l.strip_prefix("Stream -->|") {
                        routes.push(x.split('|').next().unwrap())
                    }
                }
                "erDiagram" => {
                    let f: Vec<_> = l.split_whitespace().collect();
                    match f.as_slice() {
                        [a, "||--o{", _, ":", _] => parent = a,
                        [t, "{"] => {
                            table = t;
                            columns.clear()
                        }
                        ["}"] => {
                            sql += &format!(
                                "CREATE TABLE IF NOT EXISTS {table}({});",
                                columns.join(",")
                            )
                        }
                        ["TEXT", name, attrs @ ..] => {
                            let suffix = match attrs {
                                ["PK"] => {
                                    if table == parent {
                                        key = name
                                    }
                                    " PRIMARY KEY".into()
                                }
                                ["FK"] => format!(" REFERENCES {parent}({key})"),
                                [] => String::new(),
                                _ => panic!("bad attribute"),
                            };
                            columns.push(format!("{name} TEXT NOT NULL{suffix}"))
                        }
                        _ => panic!("invalid ER line {l}"),
                    }
                }
                _ => panic!("unknown diagram"),
            }
        }
    }
    assert!(
        tests.iter().all(|e| edges.contains_key(&("Active", e)))
            && routes.len() >= 7
            && sql.contains("REFERENCES")
    );
    let mut src =
        String::from("pub fn transition(s:&str,e:&str)->Option<&'static str>{match (s,e){");
    for ((a, e), b) in edges {
        src += &format!("({a:?},{e:?})=>Some({b:?}),")
    }
    src += "_=>None}}";
    src += &format!(
        "pub const ROUTES:&[&str]=&{routes:?};pub const TEST_EVENTS:&[&str]=&{tests:?};pub const DDL:&str={sql:?};"
    );
    fs::write(format!("{dir}/contract.rs"), src).unwrap()
}
