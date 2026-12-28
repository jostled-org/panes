import init, { Stations, samples } from './browser.js'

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
  if (selected === undefined) return dialog.close()
  get('station').textContent = board.label(selected)
  get('metric').textContent = board.metric()
  if (!dialog.open) dialog.showModal()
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
dialog.addEventListener('cancel', event => {
  event.preventDefault()
  dispatch('dismiss')
})
new ResizeObserver(([entry]) => {
  const scale = parseFloat(getComputedStyle(filter).fontSize) / 16
  board.resize(entry.contentRect.width, Math.max(innerHeight, 320), scale)
}).observe(get('demo'))

const start = samples(false)
const end = samples(true)
for (let index = 0; index < start.length; index += 2) {
  const button = document.createElement('button')
  const name = document.createElement('small')
  const output = document.createElement('span')
  name.textContent = String(index / 2 + 1).padStart(2, '0') + '  ' + start[index]
  output.textContent = start[index + 1]
  button.setAttribute('aria-pressed', 'false')
  button.onclick = () => {
    const next = button.getAttribute('aria-pressed') !== 'true'
    button.setAttribute('aria-pressed', String(next))
    output.textContent = (next ? end : start)[index + 1]
  }
  button.append(name, output)
  get('samples').append(button)
}
renderRows()
if (location.hash !== '#catalog') filter.focus({preventScroll: true})
