// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
const byId=id=>document.getElementById(id)
const resultsById=new Map(cases), pageSize=20
let offset=0
for(const [group] of groups) byId('suite').add(new Option(group))
function draw(){
  const search=byId('query').value.toLowerCase()
  const matched=[]
  for(const [suite,ids] of groups){
    if(byId('suite').selectedIndex && byId('suite').value!==suite) continue
    for(const id of ids){
      const state=resultsById.get(id)||'missing'
      if(byId('state').selectedIndex && byId('state').value!==state) continue
      if(id.toLowerCase().includes(search))matched.push([id,suite,state])
    }
  }
  const grid=document.createElement('table')
  for(const row of [['Test ID','Suite','Status'],...matched.slice(offset,offset+pageSize)]){
    const tr=grid.insertRow()
    for(const text of row)tr.insertCell().textContent=text
    if(['fail','missing'].includes(row[2]))tr.className='miss'
  }
  byId('list').replaceChildren(grid)
  byId('range').textContent=(matched.length?offset+1:0)+'–'+Math.min(offset+pageSize,matched.length)+' of '+matched.length
  byId('back').disabled=offset===0
  byId('next').disabled=offset+pageSize>=matched.length
}
for(const input of ['suite','query','state'])byId(input).oninput=()=>{ offset=0; draw() }
byId('back').onclick=()=>{offset-=pageSize;draw()}
byId('next').onclick=()=>{offset+=pageSize;draw()}
draw()
