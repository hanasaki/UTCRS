// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
// Harvest candidate. Keep aggregation in UTCRS, presentation in the template.
const fs=require('node:fs'), path=require('node:path')
const read=p=>fs.readFileSync(p,'utf8'), load=p=>JSON.parse(read(p))
const out='docs/site/quality/', save=(file,s)=>fs.writeFileSync(out+file,s)
const clean=p=>p.split('/projects/').pop().replace(/^.*\/out\/contract.rs$/,'contract.rs')
const run=load('evidence/rollup.json'), old=load('engineering/baseline-tests.json')
const before=load('engineering/baseline-coverage.json'), cov=load('evidence/llvm.json').data[0]
const esc=x=>String(x).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
const fmt=n=>n.toLocaleString('en-US'), sign=n=>(n>0?'+':'')+fmt(n)
const table=(head,rows)=>'<div class="scroll"><table><thead><tr>'+head.split('|').map(x=>'<th>'+x+'</th>').join('')+'</tr></thead><tbody>'+rows.map(row=>'<tr>'+row.map(c=>'<td>'+c+'</td>').join('')+'</tr>').join('')+'</tbody></table></div>'
const link=(href,name)=>'<a href="'+href+'">'+esc(name)+'</a>'
const page=(name,body)=>'<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+esc(name)+' · Hanaden</title><link rel="stylesheet" href="../assets/style.css"><link rel="stylesheet" href="quality.css"><header><div><a href="../index.html">H &nbsp; Hanaden</a><a href="../business/product/index.html">Product</a><a href="../technical/product/index.html">Technical</a><a href="index.html">Quality</a></div></header><main>'+body+'<footer>© 2026 Frederick Bloom · AGPL-3.0-only · UTCRS 0.0.1 · Development</footer></main></html>'
const pct=m=>m?.count?(100*m.covered/m.count).toFixed(2)+'%':'—'
const measures=['lines','branches','functions','regions']
const details=read('target/instrumentation/source.txt').split(/^(\/[^\n]+\.rs):\n/gm)
const source=new Map()
for(let i=1;i<details.length;i+=2) source.set(clean(details[i]),details[i+1])
const coverageRows=cov.files.map(({filename,summary},i)=>{
  const key=clean(filename), prior=before.files.find(f=>f.filename===key)?.summary
  const lines=source.get(key)
  if(!lines)throw Error('No listing for '+key)
  const rows=lines.split('\n').map(line=>{
    const hit=line.match(/^\s*(\d+)\|\s*([0-9.kM]+)\|/)
    const cls=hit?(hit[2]==='0'?'miss':'hit'):''
    return '<span class="'+cls+'">'+esc(line)+'</span>'
  })
  save('file-'+i+'.html',page(key,'<p>'+link('index.html#coverage','← Coverage')+'</p><h1>'+esc(key)+'</h1><p>LLVM execution counts · green executed · red missed · unshaded non-instrumented. Branch counts appear below their line.</p><pre>'+rows.join('\n')+'</pre>'))
  return [link('file-'+i+'.html',key),pct(prior?.lines),pct(summary.lines),pct(prior?.branches),pct(summary.branches),pct(summary.functions)]
})
for(const f of cov.files) f.filename=clean(f.filename)
const metrics=measures.map(k=>{
  const a=before.totals[k],b=cov.totals[k]
  return [k,pct(a),pct(b),sign(Number((b.percent-a.percent).toFixed(2)))+' pp',b.covered+' / '+b.count,'<meter max="100" value="'+b.percent+'"></meter>']
})
const suites=run.children.map(s=>{
  const a=old.children.find(o=>o.id===s.id)
  return [esc(s.id),a?fmt(a.expected):'New',fmt(s.expected),fmt(s.passed),s.failed,s.missing.length]
})
const median=v=>v.toSorted((a,b)=>a-b)[Math.floor(v.length/2)]
const samples=load('engineering/benchmark.json')
const perf=Object.entries(samples).map(([name,[a,b]])=>{
 const med=(v,i)=>median(v.map(r=>r[i]))
 const latency=v=>med(v,0).toFixed(2)
 const change=i=>sign(Number((100*(med(b,i)/med(a,i)-1)).toFixed(1)))+'%'
 return [name,latency(a),latency(b),change(0),fmt(med(a,1)),fmt(med(b,1)),change(1)]
})
const results=load('evidence/results.json'), cases=results.map(o=>[o.id,o.status])
const tests=read('evidence/tests.log').split('failures:')[1]||''
const inventory=load('fixtures/expected.json')
const collection=inventory.suites.map(g=>[g.id,g.tests.map(t=>t.id)])
save('cases.js','// © 2026 Frederick Bloom · AGPL-3.0-only\nconst cases='+JSON.stringify(cases)+', groups='+JSON.stringify(collection))
save('evidence.json',JSON.stringify({old,run,coverage:cov,baseline:before,samples,packages:load('evidence/packages.json')}))
const sizes=load('engineering/size.json')
const volumes=sizes.map(([key,a,b,scope])=>[key,fmt(a),fmt(b),sign(b-a),scope])
const section=(id,title,text)=>'<section id="'+id+'"><h2>'+title+'</h2>'+text+'</section>'
const nav=['tests','coverage','cost','performance','delivery'].map(k=>link('#'+k,k)).join(' ')
save('index.html',page('Engineering evidence',
'<p class="eyebrow">UTCRS &nbsp; / &nbsp; ENGINEERING EVIDENCE &nbsp; / &nbsp; 0.0.1</p><h1>Can we promote this build?</h1>'+
'<p class="status">'+(run.ok?'Test gate passed':'Hold promotion')+' · '+fmt(run.passed)+' passed out of '+fmt(run.expected)+' expected · '+run.failed+' failed · '+run.missing.length+' missing</p>'+
'<nav>'+nav+'</nav><p>Compare the original delivery with the revised development build. Select any file for its source and execution counts.</p>'+
section('tests','Test inventory','<p>Both runs use the same 12,303 historical checks. The revision adds one reporting regression and five service tests. The expected inventory is maintained independently of discovery.</p>'+
table('Suite|Original|Expected|Passed|Failed|Missing',suites)+
'<details open><summary>Failure diagnostics · complete captured assertion</summary><pre>'+esc(tests.trim()||'No assertion captured')+'</pre></details>'+
'<p>The original socket failure remains open. This host denies named Unix socket creation. Rerun on a permitted host before promotion. The TCP service passes its separate checks.</p>'+
'<label>Filter <input id="query" type="search" placeholder="Test name"></label> <select id="suite" aria-label="Suite"><option>All suites</option></select> <select id="state" aria-label="Outcome"><option>All outcomes</option><option>fail</option><option>pass</option><option>missing</option></select><div id="list"></div><button id="back">Previous</button> <output id="range"></output> <button id="next">Next</button> · <a href="junit.xml" download>JUnit XML</a> · <a href="evidence.json" download>Metrics JSON</a>')+
section('coverage','Coverage and source',table('Measure|Original|Revised|Change|Covered|Ratio',metrics)+
'<p>LLVM workspace totals include xtask and the generated contract. Additional service paths change the denominator. A dash means there are no comparable instrumented points. Tests and third-party code are excluded.</p>'+
table('File|Old lines|New lines|Old branches|New branches|Functions',coverageRows))+
section('cost','Engineering cost and reuse',table('Group|Original|Revised|Net|Reason',volumes)+
'<p>Only equivalent implementation counts toward savings. Additional controls for network access, lifecycle handling, licensing and delivery controls are shown separately. The 12-crate reporting dependency graph works without deploying the server. '+link('../technical/delivery/comparison.html','Accounting method')+'</p>')+
section('performance','Performance and memory',table('Operation|Old ms|New ms|Δ time|Old KiB|New KiB|Δ peak',perf)+
'<p>Seven alternating measurements per binary after one warm-up, on Linux x86-64. Median wall time includes process and timer overhead. Memory is the median peak RSS. Same archived 12,303 observations, including the failed case. Negative changes mean lower cost. Short timings are noisy. Download the samples in Metrics JSON.</p>')+
section('delivery','Packaging and quality','<p>28 distribution packages from 29 workspace members. The engineering task stays internal. Rustfmt and Clippy with warnings denied passed. Independent reporting and SDK consumers, Cargo CLI installation, mise checksum rejection and reinstall passed. OCI execution and remote publication were not verified.</p><p>'+link('../technical/product/cargo.html','Cargo')+' · '+link('../technical/product/mise.html','mise')+' · '+link('../files/engineering-review.pdf','Engineering review PDF')+'</p>')+
'<script src="cases.js"></script><script src="filter.js"></script>'))
