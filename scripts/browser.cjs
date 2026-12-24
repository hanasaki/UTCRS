// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
const fs=require('node:fs'), path=require('node:path'), assert=require('node:assert/strict')
const {pathToFileURL}=require('node:url'),{chromium}=require('playwright')
const root=path.resolve('docs/site')
const pages=fs.readdirSync(root,{recursive:true}).filter(f=>f.endsWith('.html'))
async function check(){
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM})
 const errors=[]
 try{
  for(const width of [320,390,1366]){
   const page=await browser.newPage({viewport:{width,height:840},offline:true,reducedMotion:'reduce'})
   page.on('pageerror',error=>errors.push(error.message))
   for(const file of pages){
    const full=path.join(root,file)
    await page.goto(pathToFileURL(full).href)
    for(const item of await page.locator('a[href],script[src],link[rel="stylesheet"]').evaluateAll(es=>es.map(e=>e.href||e.src))){
     const url=new URL(item)
     if(url.protocol==='file:'&&!fs.existsSync(decodeURIComponent(url.pathname))) errors.push([file,item])
    }
    if(await page.locator('.mermaid').count())await page.locator('.mermaid svg').first().waitFor()
    if(await page.evaluate(()=>document.documentElement.scrollWidth>window.innerWidth))errors.push([file,width])
    if(file==='quality/index.html'){
     await page.fill('#query','socket')
     await page.selectOption('#state','fail')
     assert.match(await page.innerText('#list'),/socket/)
     await page.fill('#query','')
     await page.selectOption('#state','pass')
     await page.click('#next')
     assert.match(await page.innerText('#range'),/^21–40/)
    }
   }
   await page.close()
  }
 }finally{await browser.close()}
 console.log(pages.length+' pages, three viewports',errors)
 assert.equal(errors.length,0)
}
check().catch(e=>{console.error(e);process.exitCode=1})
