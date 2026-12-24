// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
fn main(){
let mut s=String::from(r#"// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{model::*,coverage,regression};
fn obs(n:usize)->Vec<Observation>{(0..6).map(|i|Observation::new(&i.to_string(),if n&(1<<i)>0{Status::Pass}else{Status::Fail})).collect()}
fn delta(a:usize,b:usize){let d=regression::compare(&obs(a),&obs(b));assert_eq!(d.regressed.len(),(a&!b).count_ones() as usize);assert_eq!(d.fixed.len(),(b&!a).count_ones() as usize);assert_eq!(d.changed.len(),(a^b).count_ones() as usize)}
fn sample(n:usize)->coverage::Coverage{let mut s=String::from("SF:src.rs\n");for i in 0..6{let x=(n>>i)&1;s+=&format!("DA:{},{x}\nBRDA:{},0,1,{x}\n",i+1,i+1)}coverage::parse(&s).unwrap()}
fn union(a:usize,b:usize){let mut c=sample(a);c.add(sample(b));for m in [c.lines,c.branches]{assert_eq!(m.len(),6);assert_eq!(m.values().filter(|&&x|x).count(),(a|b).count_ones() as usize)}}
"#);
for i in 0..64{for j in 0..64{for name in ["delta","union"]{s+=&format!("#[test] fn {name}_{i:02}_{j:02}(){{{name}({i},{j})}}\n");}}}
std::fs::write("projects/sdk/tests/pairs.rs",s).unwrap()}
