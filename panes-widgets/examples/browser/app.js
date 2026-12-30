import init, { Stations, Gallery, Matrix } from './browser.js'

await init()
const board = new Stations()
const get = id => document.getElementById(id)
const filter = get('filter')
const dialog = document.querySelector('dialog')
const rows = get('rows')
const target = key => document.querySelector(`[data-key="${key}"]`)

function renderRows() {
  const buttons = Array.from(board.keys(), key => {
    const button = document.createElement('button')
    const value = document.createElement('span')
    value.textContent = board.reading(key)
    button.className = 'row'
    button.dataset.key = String(key)
    button.setAttribute('aria-label', board.label(key))
    button.setAttribute('aria-description', value.textContent)
    button.append(board.label(key), value)
    return button
  })
  rows.replaceChildren(...buttons)
  get('empty').hidden = buttons.length !== 0
}

function showFocus(activated) {
  const name = board.name()
  get('trace').textContent = name ? 'Focus · ' + name : ''
  get('trace').dataset.key = String(board.current() ?? '')
  get('trace').dataset.activated = String(activated ?? '')
}

function renderDialog() {
  const selected = board.active()
  if (selected === undefined) return modal.close()
  get('station').textContent = board.label(selected)
  get('metric').textContent = board.metric()
  modal.open()
}

function dispatch(command, key = 0) {
  const activated = board.event(command, key)
  if (activated === 91) renderRows()
  renderDialog()
  target(board.current())?.focus()
  showFocus(activated)
}

function update() {
  board.update()
  renderRows()
  get('metric').textContent = board.metric()
}

function applyFilter() {
  board.filter(filter.value)
  renderRows()
  showFocus()
}
filter.addEventListener('input', event => {
  if (!event.isComposing) applyFilter()
})
filter.addEventListener('compositionend', applyFilter)
get('update').onclick = update

document.addEventListener('focusin', event => {
  const key = event.target.dataset.key
  board.event(key ? 'focus' : 'blur', Number(key ?? 0))
  showFocus()
})
window.addEventListener('blur', () => {
  board.event('blur', 0)
  showFocus()
})
window.addEventListener('focus', () => {
  const key = document.activeElement?.dataset.key
  if (key) board.event('focus', Number(key))
  showFocus()
})
get('demo').addEventListener('keydown', event => {
  if (event.isComposing) return
  const key = event.target.dataset.key
  if (!key) return
  const action = {ArrowDown:'down', ArrowUp:'up', Enter:'activate', ' ':'activate'}[event.key]
  if (!action || (action === 'activate' && event.target === filter)) return
  event.preventDefault()
  if (event.repeat && action === 'activate') return
  dispatch(action, Number(key))
})
get('demo').addEventListener('click', event => {
  const button = event.target.closest('button[data-key]')
  if (button) dispatch(event.pointerType === 'touch' ? 'touch' : 'pointer', Number(button.dataset.key))
})
const modal = bindModal(dialog, () => dispatch("dismiss"), () => target(board.current()))
new ResizeObserver(([entry]) => {
  const scale = parseFloat(getComputedStyle(filter).fontSize) / 16
  board.resize(entry.contentRect.width, Math.max(innerHeight, 320), scale)
}).observe(get('demo'))

import { bindWidgets, bindModal, bindGrid, bindVirtualGrid } from './widgets.js'

const gallery = new Gallery()
const styles = document.createElement('style')
styles.textContent = gallery.styles()
document.head.append(styles)
const previews = new Map()
const positioned = () => get('layout').value === 'wasm'

function drawSample(key) {
  const preview = previews.get(key)
  preview.innerHTML = gallery.markup(key, preview.clientWidth, positioned())
  const panel = preview.querySelector('[data-panel]')
  preview.style.height = panel?.style.height ?? ''
}

function drawSamples() {
  for (const key of previews.keys()) drawSample(key)
}

function sampleAction(id, index, value, target) {
  const key = Number(id)
  if (target.type === 'password') return
  try {
    const intent = gallery.send(key, index, value)
    get('event').textContent = previews.get(key).previousElementSibling.textContent + ' · ' + intent
    target.removeAttribute('aria-invalid')
    if (intent === 'Dismiss' && key !== 39) return dismissSample(key)
    if (target.type === 'range' || (intent === 'Edit' && ![24,32].includes(key))) return
    const caret = target.selectionStart
    drawSample(key)
    const next = previews.get(key).querySelector('[data-part="' + index + '"]')
    next?.focus({preventScroll:true})
    if (caret != null) next?.setSelectionRange(caret,caret)
  } catch (error) {
    target.setAttribute('aria-invalid','true')
    get('event').textContent = String(error)
  }
}

function dismissSample(key) {
  const reopen = document.createElement('button')
  reopen.textContent = 'Show again'
  reopen.onclick = () => drawSample(key)
  previews.get(key).replaceChildren(reopen)
  reopen.focus({preventScroll:true})
}

gallery.names().forEach((name, index) => {
  const key = index + 1
  const card = document.createElement('article')
  const title = document.createElement('h3')
  const preview = document.createElement('div')
  preview.className = 'preview'
  title.textContent = String(key).padStart(2,'0') + '  ' + name
  card.append(title, preview)
  get('samples').append(card)
  previews.set(key, preview)
})
drawSamples()
bindWidgets(get('samples'),sampleAction)
bindGrid(get("samples"),(key,column,delta)=>{
  try {gallery.grid_action(column,delta); drawSample(Number(key))}
  catch(error){get("event").textContent=String(error)}
})
get('layout').onchange = () => {drawSamples(); drawMatrix()}
window.addEventListener('resize', () => {
  if (positioned()) drawSamples()
})
renderRows()
if (location.hash !== '#catalog') filter.focus({preventScroll: true})

const matrix = new Matrix()
const matrixPanel = get('matrix')
function drawMatrix() {
  matrixPanel.innerHTML = matrix.markup(matrixPanel.clientWidth, matrixPanel.clientHeight, positioned())
}
drawMatrix()
get('matrix-order').onclick = event => {
  const reversed = event.target.getAttribute('aria-pressed') === 'false'
  matrix.reorder(reversed)
  event.target.setAttribute('aria-pressed', String(reversed))
  drawMatrix()
}
bindVirtualGrid(matrixPanel, (key, action) => {
  if (key !== '82') return
  switch (action.type) {
    case 'navigate': matrix.navigate(action.key); break
    case 'scroll': matrix.scroll(action.rows,action.columns); break
    case 'activate': matrix.activate(BigInt(action.row),BigInt(action.column)); break
  }
  drawMatrix()
})
