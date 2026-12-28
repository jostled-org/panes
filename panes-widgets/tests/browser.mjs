// Run with Playwright and the generated site directory. Requests stay in the browser process.
import { strict as assert } from 'node:assert'
import { readFile } from 'node:fs/promises'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
const require = createRequire(import.meta.url)
const { webkit } = require(process.env.PLAYWRIGHT_CORE || 'playwright-core')
const browser = await webkit.launch({ executablePath: process.env.WEBKIT_PATH })
const root = resolve(process.argv[2])
const mime = { 'index.html':'text/html', 'browser.js':'application/javascript', 'widgets.js':'application/javascript', 'app.js':'application/javascript', 'browser_bg.wasm':'application/wasm', 'style.css':'text/css' }

async function exerciseGallery(page, layout) {
  await page.locator('#layout').selectOption(layout)
  const host = layout === 'css' ? '[data-pane]' : '[data-panel]'
  const widgets = page.locator('#samples ' + host + ' [data-widget]')
  assert.equal(await widgets.count(), 39)
  assert.ok(await widgets.evaluateAll(views => views.every(view => view.offsetHeight > 0 && view.offsetWidth > 0)))
  const control = key => page.locator('[data-widget="' + key + '"]')
  const east = control(9).getByRole('button',{name:'East',exact:true})
  assert.equal(await east.getAttribute('aria-description'),'32 ms')
  const shares = await east.locator('.pw-pair').evaluate(pair => {
    const [name,value] = pair.children
    const share = () => value.offsetWidth / (name.offsetWidth + value.offsetWidth)
    name.textContent = 'Name'.repeat(60)
    const shortValue = share()
    value.textContent = 'Value'.repeat(60)
    const bothLong = share()
    const clipped = [name,value].every(el => el.scrollWidth > el.clientWidth && getComputedStyle(el).textOverflow === 'ellipsis')
    name.textContent = 'East'
    const shortName = share()
    value.textContent = '32 ms'
    return {shortValue,bothLong,shortName,clipped}
  })
  assert.ok(shares.shortValue < 0.4 && shares.shortName > 0.6, JSON.stringify(shares))
  assert.ok(shares.clipped && Math.abs(shares.bothLong - 0.4) < 0.01, JSON.stringify(shares))
  await east.getByText('32 ms').click()
  assert.equal(await east.getAttribute('aria-pressed'),'true')
  assert.equal(await control(21).getByRole('radio',{name:'East',exact:true}).getAttribute('aria-description'),'32 ms')
  const check = control(5).getByRole('checkbox')
  const checked = await check.isChecked()
  await check.click()
  assert.equal(await check.isChecked(), !checked)
  await control(27).getByRole('slider').press('ArrowRight')
  assert.equal(await control(27).locator('output').textContent(), layout === 'css' ? '70' : '75')
  await control(17).locator('button[aria-expanded]').click()
  assert.equal(await control(17).getByText('North').isVisible(), layout === 'wasm')
  await control(16).getByRole('button',{name:/ms/}).click()
  assert.match(await control(16).innerText(), layout === 'css' ? /↑/ : /↓/)
  assert.equal(await control(16).getByRole("columnheader").count(),2)
  assert.equal(await control(17).getByRole("button",{name:/^(Expand|Collapse) Stations$/}).count(),1)
  const date = control(26).locator("input")
  const initial = await date.inputValue()
  await control(26).getByText("+1 day").click()
  assert.notEqual(await date.inputValue(),initial)
  await control(39).getByText("+ Add filter").click()
  await control(39).locator("input").fill("North")
  await control(39).getByText("Apply").click()
  assert.equal(await control(39).getByText("Station = North").count(),1)
  await control(39).getByText("Remove").last().click()
  const grid = control(34)
  const cell = grid.locator("[role=gridcell]").first()
  const beforeWidth = await cell.evaluate(el=>el.style.flexGrow)
  await cell.locator("button").press("Shift+ArrowRight")
  assert.ok(Number(await cell.evaluate(el=>el.style.flexGrow))>Number(beforeWidth))
  await grid.dispatchEvent("wheel",{deltaY:100})
  assert.equal(await grid.locator("[role=row]").first().getAttribute("aria-rowindex"),"2")
  await grid.dispatchEvent("wheel",{deltaY:-100})
  assert.equal(await grid.locator("[role=row]").first().getAttribute("aria-rowindex"),"1")
  const combo = control(24).locator('input')
  await combo.fill('Wes')
  assert.equal(await control(24).locator('button').count(), 1)
  await control(24).getByText('West').click()
  assert.equal(await combo.inputValue(), 'West')
  await control(38).getByText('Next').click()
  assert.match(await control(38).innerText(), layout === 'css' ? /2 \/ 4/ : /3 \/ 4/)
  assert.ok(!(await control(23).innerHTML()).includes('hidden-value'))
}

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
    const cards = page.locator('#samples [data-widget]')
    await cards.first().waitFor({timeout: 8000}).catch(error => { throw new Error(errors.join("\n") || error.message) })
    assert.equal(await cards.count(),39)
    if (mode === 'pointer') {
      await exerciseGallery(page, 'css')
      await exerciseGallery(page, 'wasm')
    }
    const trace = () => page.locator('#trace').evaluate(el => [el.dataset.key,el.dataset.activated,el.textContent])
    const search = page.getByRole('searchbox')
    await search.fill('north')
    const north = page.locator('#rows').getByRole('button',{name:'North',exact:true})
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
    await page.waitForSelector('#demo dialog',{state:'hidden'})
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
