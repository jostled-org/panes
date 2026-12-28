import { strict as assert } from 'node:assert'
import { readFile } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
const require = createRequire(import.meta.url)
const { webkit } = require(process.env.PLAYWRIGHT_CORE || 'playwright-core')
const browser=await webkit.launch({executablePath:process.env.WEBKIT_PATH})
const mime={js:'text/javascript',html:'text/html',wasm:'application/wasm',ttf:'font/ttf'}
try {
  for(const layout of ['CSS','WASM']){
    const page=await browser.newPage({viewport:{width:980,height:800},hasTouch:true})
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    await page.route('**/*',async route=>{
      const file=new URL(route.request().url()).pathname.slice(1)||'index.html'
      const type=mime[file.split('.').pop()]
      if(!type || file.includes('/')) return route.abort()
      await route.fulfill({contentType:type,body:await readFile(resolve(process.argv[2],file))})
    })
    await page.goto('https://charts.test/')
    page.setDefaultTimeout(5000)
    await page.locator('#gallery article').first().waitFor()
    await page.locator('#layout').selectOption(layout)
    const cards=page.locator('article svg[tabindex]')
    assert.equal(await cards.count(),10)
    assert.equal(await page.locator(layout==="CSS" ? "article [data-pane]" : "article [data-panel]").count(),10)
    assert.ok(await cards.evaluateAll(nodes=>nodes.every(n=>n.getBoundingClientRect().height>160)))
    assert.equal(await page.locator('#dashboard [data-widget]').count(),2)
    const metric=page.locator('#dashboard output')
    const first=cards.first()
    await first.press('ArrowRight')
    await first.press('Enter')
    assert.match(await metric.innerText(),/North/)
    const check=page.getByRole('checkbox')
    await check.click()
    assert.ok(await check.isChecked())
    assert.ok(!(await first.locator('desc').textContent()).includes('West'))
    for(let i=0;i<10;i++){
      const chart=cards.nth(i)
      await chart.press(i===9?'Shift+ArrowRight':'ArrowRight')
      assert.ok(await chart.evaluate(el=>el===document.activeElement && el.getBoundingClientRect().width>0))
    }
    const start=page.locator('#start'),end=page.locator('#end')
    assert.equal(await start.inputValue(),'1')
    await page.getByText('Append sample').click()
    assert.equal(await end.inputValue(),'11')
    await first.tap()
    await cards.nth(4).click()
    await page.getByText('Switch theme').click()
    await page.setViewportSize({width:355,height:730})
    await page.getByRole('button',{name:'Live',exact:true}).click()
    assert.equal(await end.inputValue(),'12')
    await start.fill('15')
    await page.getByText('Inspect range').click()
    assert.match(await page.locator('#readout').textContent(),/domain/)
    assert.deepEqual(errors,[])
    await page.close()
    process.stdout.write(layout+' charts passed\n')
  }
} finally { await browser.close() }
