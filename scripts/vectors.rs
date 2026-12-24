// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
//! Regenerate the exhaustive suite tests. The oracle uses base-four digits independently of the engine.
fn main(){
 let mut out=String::from("// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only\nuse hanaden_utcrs::{model::*,reporting::report};\nfn check(n:usize) {let mut root=Suite::new(\"release\");let mut seen=vec![];let mut expected=[0;4];for i in 0..6{let k=(n/4usize.pow(i))%4;expected[k]+=1;let id=format!(\"case{i}\");let mut child=Suite::new(&format!(\"leaf{i}\")); child.tests.push(Case::new(&id));root.suites.push(child);if k!=3{seen.push(Observation::new(&id,[Status::Pass,Status::Fail,Status::Skip][k]));}}let r=report(&root,&seen).unwrap();assert_eq!([r.passed,r.failed,r.skipped,r.missing.len()],expected);assert_eq!(r.ok,n==0);assert_eq!(r.children.len(),6);}\n");
 for i in 0..4096{out.push_str(&format!("#[test] fn suite_{i:04}() {{check({i})}}\n"));}
 std::fs::write("projects/sdk/tests/matrix.rs",out).unwrap()
}
