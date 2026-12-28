// Run with Playwright and the generated site directory. Requests stay in the browser process.
import { strict as assert } from 'node:assert'
import { readFile } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
const require = createRequire(import.meta.url)
const { webkit } = require(process.env.PLAYWRIGHT_CORE || 'playwright-core')
const browser = await webkit.launch({ executablePath: process.env.WEBKIT_PATH })
const root = resolve(process.argv[2])
const mime = { 'index.html':'text/html', 'browser.js':'application/javascript', 'app.js':'application/javascript', 'browser_bg.wasm':'application/wasm', 'style.css':'text/css' }

function activate(mode, button, keyboard) {
  if (mode === 'keyboard') return keyboard()
  if (mode === 'touch') return button.tap()
  return button.click()
}

try {
  for (const mode of ['keyboard','pointer','touch']) {
    const page = await browser.newPage({ viewport: { width: mode === 'touch' ? 320 : 980, height: 720 }, hasTouch: mode === 'touch' })
    const errors = []
    page.on('pageerror', error => errors.push(error.message))
    await page.route('**/*', async route => {
      const file = new URL(route.request().url()).pathname.slice(1) || 'index.html'
      if (!Object.hasOwn(mime, file)) return route.abort()
      await route.fulfill({ contentType: mime[file], body: await readFile(resolve(root,file)) })
    })
    await page.goto('https://gallery.test/')
    assert.deepEqual(errors, [])
    const cards = page.locator('#samples button')
    await cards.first().waitFor({timeout: 8000}).catch(error => { throw new Error(errors.join("\n") || error.message) })
    assert.equal(await cards.count(),39)
    const changes = await cards.evaluateAll(elements => elements.map(button => {
      const before = button.textContent
      button.click()
      const changed = button.textContent !== before && button.getAttribute('aria-pressed') === 'true'
      button.click()
      return changed && button.textContent === before
    }))
    assert.ok(changes.every(Boolean))
    const trace = () => page.locator('#trace').evaluate(el => [el.dataset.key,el.dataset.activated,el.textContent])
    const search = page.getByRole('searchbox')
    await search.fill('north')
    const north = page.getByRole('button',{name:'North',exact:true})
    await activate(mode, north, async () => {
      await search.press('ArrowDown')
      assert.deepEqual(await trace(),['10','','Focus · North'])
      await page.keyboard.press('Enter')
    })
    assert.deepEqual(await trace(),['90','10','Focus · Close details'])
    assert.equal(await page.locator('#metric').innerText(),'18 ms')
    const refresh = page.locator('#refresh')
    await activate(mode, refresh, async () => {
      await page.keyboard.press('ArrowDown')
      assert.equal(await refresh.evaluate(el => el === document.activeElement), true)
      await page.keyboard.press('Enter')
    })
    assert.equal(await page.locator('#metric').innerText(),'24 ms')
    assert.deepEqual(await trace(),['91','91','Focus · Update readings'])
    await page.setViewportSize({width:375,height:740})
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%' })
    await activate(mode, page.locator('#close'), () => page.keyboard.press('Escape'))
    await page.waitForSelector('dialog',{state:'hidden'})
    assert.deepEqual(await trace(),['10',mode === 'keyboard' ? '' : '90','Focus · North'])
    assert.equal(await north.evaluate(el=>el===document.activeElement),true)
    if (mode === 'keyboard') {
      await search.fill('24 ms')
      await search.press('ArrowDown')
      await page.keyboard.press('Enter')
      const details = page.getByRole('dialog', {name: 'North'})
      assert.ok(await details.isVisible())
      await page.keyboard.press('ArrowDown')
      await page.keyboard.press('Enter')
      assert.equal(await page.locator('#metric').innerText(),'18 ms')
      assert.ok(await details.isVisible(), 'Details must keep the accessible name after a live reading stops matching')
      await page.keyboard.press('Escape')
      assert.equal(await search.evaluate(el => el === document.activeElement), true)
    }
    await search.fill('zzz')
    assert.equal(await page.locator('#empty').isVisible(),true)
    assert.equal(await page.evaluate(()=>document.body.scrollWidth<=innerWidth),true)
    assert.deepEqual(errors,[])
    await page.close()
    process.stdout.write(mode+' passed\n')
  }
} finally {
  await browser.close()
}
