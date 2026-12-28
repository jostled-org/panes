import {strict as assert} from 'node:assert'
import {readFile} from 'node:fs/promises'
import {createRequire} from 'node:module'
import {resolve} from 'node:path'
const require=createRequire(import.meta.url)
const {webkit}=require(process.env.PLAYWRIGHT_CORE || 'playwright-core')
const browser=await webkit.launch({executablePath:process.env.WEBKIT_PATH})
const types={html:'text/html',js:'application/javascript',wasm:'application/wasm'}
const base=resolve(process.argv[2]||'target/leptos-web')
const sets=process.argv.length>3?process.argv.slice(3):['layout','widgets','charts','both']
async function open(set){
 const page=await browser.newPage({viewport:{width:1120,height:800},hasTouch:true,reducedMotion:'reduce',deviceScaleFactor:2})
 page.setDefaultTimeout(5000)
 const errors=[]
 page.on('pageerror',e=>{errors.push(e.message);process.stderr.write(e.message+'\n')})
 page.on('console',m=>{if(m.type()==='error') process.stderr.write(m.text()+'\n')})
 await page.addInitScript(()=>{
  let observers=0,listeners=0,queries=0
  const add=MediaQueryList.prototype.addEventListener
  const remove=MediaQueryList.prototype.removeEventListener
  MediaQueryList.prototype.addEventListener=function(...args){queries++;return add.apply(this,args)}
  MediaQueryList.prototype.removeEventListener=function(...args){queries--;return remove.apply(this,args)}
  const Original=ResizeObserver
  window.ResizeObserver=class extends Original {
    observe(...args){if(!this.live) observers++;this.live=true;super.observe(...args)}
    disconnect(){if(this.live) observers--;this.live=false;super.disconnect()}
  }
  for(const name of ['addEventListener','removeEventListener']){
    const original=window[name].bind(window)
    window[name]=(type,...rest)=>{
      if(type==='resize')listeners+=name==='addEventListener'?1:-1
      return original(type,...rest)
    }
  }
  window.resources=()=>[observers,listeners,queries]
 })
 await page.route('**/*',async route=>{
   const name=new URL(route.request().url()).pathname.slice(1)||'index.html'
   const type=types[name.split('.').pop()]
   if (!type||name.includes('/'))return route.abort()
   await route.fulfill({contentType:type,body:await readFile(resolve(base,set,name))})
 })
 await page.goto('https://panes.test/')
 await page.waitForSelector('#mounted')
 await page.waitForFunction(()=>window.resources()[0]>0)
 return {page,errors}
}
async function layouts(page){
 const boxes=await page.locator('.layouts [data-pane]').evaluateAll(nodes=>nodes.map(n=>n.getBoundingClientRect().toJSON()))
 assert.equal(boxes.length,4)
 assert.ok(boxes[0].x<boxes[1].x && boxes[2].y<boxes[3].y)
 const left=page.locator('[data-panel]').first()
 assert.equal(await left.evaluate(el=>el.style.left),'7px')
 const oldWidth=await left.evaluate(el=>el.clientWidth)
 await page.locator('[data-measure]').first().evaluate(el=>el.style.display='none')
 await page.waitForFunction(()=>document.querySelector('[data-panel]').style.display==='none')
 await page.locator('[data-measure]').first().evaluate(el=>el.style.display='')
 await page.waitForFunction(()=>document.querySelector('[data-panel]').clientWidth>0)
 await page.setViewportSize({width:550,height:830})
 await page.waitForFunction(w=>document.querySelector('[data-panel]').clientWidth!==w,oldWidth)
 await page.setViewportSize({width:1120,height:800})
}
async function lifecycle(page){
 const before=await page.evaluate(()=>window.resources())
 const ticks=page.locator('#ticks')
 const toggle=page.locator('#mount')
 for(let i=0;i<5;i++){
   const stale=await page.locator('#mounted button, #mounted [tabindex], #mounted [data-panel]').last().elementHandle()
   const chart=page.locator('#plots .pl-chart').first()
   const drag=await chart.count()
   if(drag){
     await chart.scrollIntoViewIfNeeded()
     const box=await chart.boundingBox()
     await page.mouse.move(box.x+80,box.y+50)
     await page.mouse.down()
   }
   await toggle.evaluate(el=>el.click())
   if(drag)await page.mouse.up()
   await page.waitForSelector('#mounted',{state:'detached'})
   assert.deepEqual(await page.evaluate(()=>window.resources()),[0,0,0])
   const n=await ticks.innerText()
   await stale.evaluate(el=>{el.click();el.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight'}))})
   assert.equal(await ticks.innerText(),n)
   await stale.dispose()
   await toggle.click()
   await page.waitForFunction(n=>window.resources()[0]===n,before[0])
   assert.deepEqual(await page.evaluate(()=>window.resources()),before)
   const check=page.locator('#catalog [data-control="5"] input')
   if(await check.count()){
     await check.press('Space')
     assert.equal(Number(await ticks.innerText()),Number(n)+1)
   }
 }
}
async function controls(page){
 const control=id=>page.locator('#catalog [data-control="'+id+'"]')
 const tally=page.locator('#ticks')
 assert.equal(await page.locator('#catalog [data-control]').count(),39)
 for(let id=1;id<=39;id++){
  assert.ok(await control(id).isVisible(),String(id))
  assert.ok(await control(id).getAttribute('aria-label'))
 }
 const box=control(5).locator('input')
 const old=Number(await tally.innerText())
 await box.tap()
 assert.equal(await tally.innerText(),String(old+1))
 assert.equal(await box.isChecked(),false)
 await box.press('Space')
 assert.equal(await box.isChecked(),true)
 assert.equal(await control(23).locator('input').inputValue(),'')
 await control(17).getByRole('button',{name:'Collapse Stations'}).click()
 assert.equal(await control(17).getByRole('row').count(),1)
 await control(26).getByText('+1 day').click()
 assert.match(await control(26).locator('input').inputValue(),/1970-01-02/)
 await control(27).locator('input').press('ArrowRight')
 assert.equal(await control(27).locator('output').innerText(),'70')
 await control(39).getByText('+ Add filter').click()
 await control(39).locator('input').fill('North')
 await control(39).getByText('Apply').click()
 assert.equal(await control(39).getByText('Station = North').count(),1)
 const grid=control(34)
 const cell=grid.locator('[role=gridcell]').first()
 const beforeWidth=await cell.evaluate(el=>el.style.flexGrow)
 await cell.locator('button').press('Shift+ArrowRight')
 assert.ok(Number(await cell.evaluate(el=>el.style.flexGrow))>Number(beforeWidth))
 await grid.dispatchEvent('wheel',{deltaY:100})
 assert.equal(await grid.locator('[role=row]').first().getAttribute('aria-rowindex'),'2')
 assert.ok(await grid.evaluate(el=>el===document.activeElement))
 const afterScroll=await tally.innerText()
 await page.keyboard.press('Enter')
 assert.equal(await tally.innerText(),afterScroll)
 await grid.dispatchEvent('wheel',{deltaY:-100})
 assert.equal(await grid.locator('[role=row]').first().getAttribute('aria-rowindex'),'1')
 const query=control(24).locator('input')
 await query.fill('Wes')
 await control(24).getByText('West').click()
 assert.equal(await query.inputValue(),'West')
 await control(38).getByText('Next').click()
 assert.match(await control(38).innerText(),/2 \/ 4/)
 const draft=page.locator('#board [data-control="101"] input')
 const table=page.locator('#board [role=table]')
 const row=table.locator('[data-row="18446744073709551615"]')
 const identity=await row.elementHandle()
 const editor=await draft.elementHandle()
 await draft.fill('edit in place')
 await draft.evaluate(el=>{el.setSelectionRange(3,6);el.dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}));el.value='draft 文';el.setSelectionRange(2,5);el.dispatchEvent(new InputEvent('input',{isComposing:true,bubbles:true}))})
 await page.locator('#insert').evaluate(el=>el.click())
 await table.getByText('Bytes').evaluate(el=>el.click())
 await page.setViewportSize({width:720,height:780})
 await page.evaluate(()=>document.documentElement.style.fontSize='140%')
 assert.ok(await row.evaluate((el,old)=>el===old,identity))
 assert.ok(await draft.evaluate((el,old)=>el===old,editor))
 assert.deepEqual(await draft.evaluate(el=>[el.value,el.selectionStart,el.selectionEnd]),['draft 文',2,5])
 const prior=Number(await tally.innerText())
 await draft.evaluate(el=>{
   el.dispatchEvent(new CompositionEvent('compositionend',{bubbles:true}))
   el.dispatchEvent(new InputEvent('input',{inputType:'insertCompositionText',bubbles:true}))
 })
 assert.equal(Number(await tally.innerText()),prior+1)
 const opener=row.getByText('North')
 await opener.press('Enter')
 await page.locator('dialog[open]').waitFor()
 await page.locator('dialog button').press('Tab')
 assert.ok(await page.evaluate(()=>!!document.activeElement.closest('dialog')))
 await page.keyboard.press('Escape')
 await page.waitForSelector('dialog[open]',{state:'hidden'})
 assert.ok(await opener.evaluate(el=>el===document.activeElement))
 assert.equal(await draft.inputValue(),'draft 文')
 await page.locator('#board [data-control="102"] input').fill('West')
 assert.equal(await row.count(),0)
 await page.evaluate(()=>document.documentElement.style.fontSize='')
}
async function charts(page){
 const frames=page.locator('#plots .pl-chart')
 assert.equal(await frames.count(),20)
 for(let i=0;i<20;i++){
  const frame=frames.nth(i)
  assert.ok(await frame.getAttribute('aria-label'))
  assert.equal(await frame.locator(i%2?'canvas':':scope > svg').count(),1)
  await frame.press('ArrowDown')
  assert.ok(await frame.locator('output').textContent(),String(i))
 }
 const canvas=frames.nth(1).locator('canvas')
 assert.ok(await page.evaluate(()=>window.resources()[2]>0))
 await page.evaluate(()=>{
   Object.defineProperty(window,'devicePixelRatio',{value:1,configurable:true})
   window.dispatchEvent(new Event('resize'))
 })
 await page.waitForFunction(()=>{const c=document.querySelector('#plots canvas');return c.width===Math.round(c.getBoundingClientRect().width)})
 await page.evaluate(()=>{Object.defineProperty(window,'devicePixelRatio',{value:2,configurable:true});window.dispatchEvent(new Event('resize'))})
 await page.waitForFunction(()=>{const c=document.querySelector('#plots canvas');return c.width===Math.round(c.getBoundingClientRect().width*2)})
 assert.ok(await canvas.evaluate(c=>c.width===Math.round(c.getBoundingClientRect().width*2)&&c.getContext('2d').getImageData(2,2,1,1).data[3]===255))
 const pixel=await canvas.evaluate(c=>c.getContext('2d').getImageData(2,2,1,1).data[0])
 await page.locator('#theme').click()
 assert.notEqual(await canvas.evaluate(c=>c.getContext('2d').getImageData(2,2,1,1).data[0]),pixel)
 await frames.nth(18).press('Shift+ArrowRight')
 const range=page.locator('#range')
 const frozen=await range.textContent()
 assert.match(frozen,/Fixed/)
 await page.locator('#append').click()
 assert.equal(await range.textContent(),frozen)
 await page.locator('#latest').click()
 assert.match(await range.textContent(),/Live/)
 const live=await range.textContent()
 await page.locator('#append').click()
 assert.notEqual(await range.textContent(),live)
 assert.notEqual((await frames.first().boundingBox()).width,(await frames.nth(8).boundingBox()).width)
 const dot=frames.first().locator('circle').nth(2)
 const prior=Number(await page.locator('#ticks').innerText())
 await dot.tap()
 assert.equal(Number(await page.locator('#ticks').innerText()),prior+1)
 assert.match(await page.locator('#inspect').textContent(),/North/)
 const mixed=page.locator('#linked')
 if(await mixed.count()){
   assert.match(await mixed.locator('output').textContent(),/North/)
   assert.match(await frames.first().getAttribute('aria-label'),/West/)
   await mixed.getByRole('checkbox').click()
   assert.doesNotMatch(await frames.first().getAttribute('aria-label'),/West/)
 }
}
async function benchmark(page,set){
 await page.setViewportSize({width:1120,height:800})
 const results=await page.evaluate(async()=>{
   const {memory_bytes}=await import('/leptos_gallery.js')
   const settled=()=>new Promise(requestAnimationFrame)
   await settled()
   const results=[]
   for(const [id,button] of [['virtual','scroll'],['stream','feed']]){
     const section=document.getElementById(id)
     if(!section)continue
     const control=document.getElementById(button)
     const stats=()=>[section.querySelectorAll('*').length,memory_bytes()]
     const run=async()=>{
       const start=performance.now()
       control.click()
       await Promise.resolve()
       await Promise.resolve()
       section.getBoundingClientRect()
       return performance.now()-start
     }
     for(let i=0;i<10;i++)await run()
     await settled()
     const warm=stats()
     let total=0
     for(let i=0;i<120;i++)total+=await run()
     await settled()
     const items=id==='virtual'?section.querySelectorAll('[role=row]').length:Number(document.querySelector('#points').textContent)
     results.push({id,warm,end:stats(),items,ms:Number((total/120).toFixed(2))})
   }
   return {results,bytes:memory_bytes(),nodes:document.querySelectorAll('*').length}
 })
 for(const {id,warm,end,items} of results.results){
   assert.equal(warm[0],end[0])
   assert.ok(items>0 && items<=(id==='virtual'?10:4*640))
   assert.ok(end[1]-warm[1]<2*1024*1024)
 }
 console.log(set,JSON.stringify(results))
}
try{
 for(const set of sets){
  const {page,errors}=await open(set)
  await layouts(page)
  await benchmark(page,set)
  if(['both','widgets'].includes(set)) await controls(page)
  if(['both','charts'].includes(set)) await charts(page)
  await lifecycle(page)
  assert.equal(await page.locator('#error').innerText(),'')
  assert.deepEqual(errors,[])
  await page.close()
  process.stdout.write(set+' passed\n')
 }
} finally{await browser.close()}
