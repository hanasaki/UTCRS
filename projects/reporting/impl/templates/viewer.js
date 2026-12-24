// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
const $=s=>document.querySelector(s),{rollup:r,observations:obs,context:c,delta}=data,docs=c.docs||{},cov=c.coverage||data.metrics;
const esc=x=>String(x??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;'),fmt=x=>x.toLocaleString('en-US'),labels=['#007c73','#365c99','#d79321','#a45686','#6554af','#c95027'];
const table=(heads,rows)=>'<table><thead><tr>'+heads.map(x=>'<th>'+x+'</th>').join('')+'</tr></thead><tbody>'+rows.map(row=>'<tr>'+row.map(x=>'<td>'+x+'</td>').join('')+'</tr>').join('')+'</tbody></table>';
const tile=(l,n,b)=>'<section><div class="label">'+l+'</div><div class="num">'+n+'</div><small>'+b+'</small></section>';
const percent=m=>m?.percent==null?'N/A':m.percent.toFixed(2)+'%';
const button=(name,p)=>'<button class="link" data-go="'+esc(p)+'">'+esc(name)+' →</button>';
const group=(s,depth=0)=>'<details '+(depth===0?'open':'')+'><summary>'+esc(s.id)+' &nbsp; '+fmt(s.passed)+' / '+fmt(s.expected)+' · '+(s.ok?'Passed':'Review')+'</summary>'+s.children.map(x=>group(x,depth+1)).join('')+'<small>'+fmt(s.attempts)+' attempts · '+s.missing.length+' missing · '+s.skipped+' skipped · '+s.repeated.length+' repeated</small></details>';
const measures=['lines','branches','functions'];
const metric=m=>'<div class="row"><b>'+m[0].toUpperCase()+m.slice(1)+'</b><span>'+percent(cov[m])+'</span></div><div class="meter"><i style="width:'+Number(cov[m]?.percent||0)+'%"></i></div>';
const product=['Overview','Outcomes','Adoption'],tech=['Overview','Suites','Coverage','Regression','Crates',...Object.keys(docs)],main=$('main');
let mode='Product',page='Overview';
function draw(){
$('#aud').innerHTML=['Product','Technical'].map(a=>'<button data-mode="'+a+'" class="'+(a===mode?'on':'')+'">'+a+'</button>').join('');
$('nav').innerHTML=(mode==='Product'?product:tech).map(a=>'<button data-go="'+esc(a)+'" class="'+(a===page?'on':'')+'">'+esc(a)+'</button>').join('');
const header='<div class="label">'+esc(c.title||r.id)+' &nbsp; / &nbsp; '+esc(c.version||'Local')+' &nbsp; / &nbsp; '+mode+'</div>';
let content='';
if(page==='Overview'){
const items=r.children.length?r.children:[r];let last=0;
const stops=items.map((x,i)=>{let a=last;last+=100*x.expected/r.expected;return labels[i%6]+' '+a+'% '+last+'%'}).join(',');
content='<div class="row"><h1>'+(mode==='Product'?'Verification overview':'Engineering evidence')+'</h1><span class="pill">'+(r.ok?'Suite passed':'Qualification on hold')+'</span></div><p>'+esc(c.summary||'Compare the declared inventory with the results received.')+'</p>'+
'<div class="tiles">'+tile('Tests expected',fmt(r.expected),fmt(r.attempts)+' recorded attempts')+tile('Tests passed',fmt(r.passed),fmt(r.expected-r.passed)+' outstanding · '+r.missing.length+' missing')+tile('Line coverage',percent(cov.lines),cov.lines?.percent!=null?'Executable source lines':'No measurements')+tile('Branch coverage',percent(cov.branches),cov.branches?.percent!=null?'Measured outcomes':'No measurements')+'</div>'+
'<div class="split"><section><div class="row"><h2>Test inventory</h2>'+button('Explore','Suites')+'</div><div class="chart"><div class="ring" style="background:conic-gradient('+stops+')"><div><b style="font-size:22px">'+fmt(r.expected)+'</b><small>cases</small></div></div><div class="legend">'+items.map((x,i)=>'<div class="row"><span><i class="dot" style="background:'+labels[i%6]+'"></i>'+esc(x.id)+'</span><b>'+fmt(x.expected)+'</b></div>').join('')+'</div></div><small>'+esc(c.scope||'Counts include nested suites.')+'</small></section><section><div class="row"><h2>Coverage</h2>'+button('Details','Coverage')+'</div>'+measures.map(metric).join('')+'</section></div><section><div class="row"><h2>Qualification notes</h2>'+button('Review results','Suites')+'</div>'+esc(c.note||'Inspect skipped, missing and failed tests before promotion.')+'</section>';
}else if(page==='Suites'){
content='<h1>Test suites</h1><section>'+group(r)+'</section><section><div class="row"><input id="filter" placeholder="Filter by test ID" aria-label="Test ID"><select id="status"><option value="">All outcomes</option><option>pass</option><option>fail</option><option>skip</option><option>error</option><option>timeout</option></select><span id="count"></span></div><div id="rows"></div><div class="row"><button id="prev">Previous</button><button id="next">Next</button></div></section><section><b>Missing</b> '+esc(r.missing.join(', ')||'None')+' · <b>Unexpected</b> '+esc(r.unexpected.join(', ')||'None')+'</section>';
}else if(page==='Coverage'){
content='<h1>Source coverage</h1><p>'+esc(c.instrumentation||'Merged executable entities')+'</p><section>'+measures.map(metric).join('')+(c.llvm?'<a href="llvm/index.html">Open LLVM source and branch detail →</a>':'')+'</section><section>'+table(['Source','Lines','Branches','Functions'],(c.files||[]).map(x=>[esc(x.name),...measures.map(k=>percent(x[k]))]))+'</section>';
}else if(page==='Regression'){
content='<h1>Regression history</h1><section>'+table(['Run','Passed','Failed','Scope'],(c.history||[]).map(a=>a.map(esc)))+'</section><section><h2>Comparison</h2><p>'+esc(c.baseline||'An empty baseline classifies all observations as added.')+'</p>'+Object.entries(delta).map(([k,v])=>'<details><summary>'+esc(k)+' · '+fmt(v.length)+'</summary>'+esc(v.join(', '))+'</details>').join('')+'</section>';
}else if(page==='Crates'){
content='<h1>Consumer inventory</h1><section>'+table(['Cargo package','Role','Direct dependencies'],(c.packages||[]).map(p=>[esc(p.name),esc(p.kind),esc(p.dependencies.join(', '))]))+'</section>';
}else{const md=docs[page]||c[page]||'# '+page+'\nSee the included report for measured evidence.';content='<article>'+DOMPurify.sanitize(marked.parse(md))+'</article>'}
main.innerHTML=header+content+(c.pdf?'<div class="downloads"><a href="downloads/product.pdf" download>↓ Product and business PDF</a><a href="downloads/technical.pdf" download>↓ Technical and test PDF</a></div>':'');
if(page==='Suites'){let i=0;function render(){const list=obs.filter(o=>o.id.toLowerCase().includes($('#filter').value.toLowerCase())&&(!$('#status').value||o.status===$('#status').value));$('#count').textContent=fmt(list.length)+' matches · page '+(1+i/100);$('#rows').innerHTML=table(['Test ID','Result','Detail'],list.slice(i,i+100).map(o=>[esc(o.id),'<b class="'+(o.status==='pass'?'good':'bad')+'">'+esc(o.status)+'</b>',esc(o.output)]));$('#rows').scrollTop=0;$('#prev').disabled=!i;$('#next').disabled=i+100>=list.length}
$('#filter').oninput=$('#status').onchange=()=>{i=0;render()};$('#prev').onclick=()=>{i-=100;render()};$('#next').onclick=()=>{i+=100;render()};render()}
let nodes=[...document.querySelectorAll('code.language-mermaid')].map(code=>{const d=document.createElement('div');d.className='diagram';d.textContent=code.textContent;code.parentElement.replaceWith(d);return d});if(nodes.length)mermaid.run({nodes});
}
document.addEventListener('click',e=>{let b=e.target.closest('button');if(!b)return;if(b.dataset.mode){mode=b.dataset.mode;page='Overview'}else if(b.dataset.go){page=b.dataset.go;if(!product.includes(page))mode='Technical'}else return;draw();window.scrollTo(0,0)});
if(window.mermaid)mermaid.initialize({startOnLoad:false,securityLevel:'strict',theme:'neutral'});draw();
