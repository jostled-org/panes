// The host owns application state. Dispatch stable keys as strings to preserve all 64 bits.
export function bindWidgets(root, dispatch) {
  const events = new AbortController()
  const options = { signal: events.signal }
  for (const box of root.querySelectorAll('input[aria-checked="mixed"]')) box.indeterminate = true
  function send(target) {
    const widget = target.closest('[data-widget]')
    if (!widget || target.disabled || target.readOnly) return
    dispatch(widget.dataset.widget, Number(target.dataset.part), target.value, target)
  }
  root.addEventListener('click', event => {
    const button = event.target.closest('button[data-part]')
    if (button) send(button)
  }, options)
  root.addEventListener('input', event => {
    const field = event.target
    if (event.isComposing || !field.matches('input[data-part],textarea[data-part]')) return
    if (field.type === 'range') field.nextElementSibling.textContent = field.value
    if (field.type === 'checkbox') field.removeAttribute('aria-checked')
    send(field)
  }, options)
  root.addEventListener('compositionend', event => {
    if (event.target.matches('[data-part]')) send(event.target)
  }, options)
  return () => events.abort()
}

// Native dialogs provide focus containment, Escape and inert background content.
// Use the host lookup after a refresh when the original opener may have been replaced.
export function bindModal(dialog, onDismiss, restore = () => null) {
  let opener
  function cancel(event) {
    event.preventDefault()
    onDismiss()
  }
  function close() {
    if (!dialog.open) return
    dialog.close()
    const target = restore() ?? opener
    if (target?.isConnected) target.focus({ preventScroll: true })
    opener = null
  }
  dialog.addEventListener('cancel', cancel)
  return {
    open() {
      if (dialog.open) return
      opener = document.activeElement
      dialog.showModal()
    },
    close,
    dispose() {
      dialog.removeEventListener('cancel', cancel)
      close()
    }
  }
}

// Bind to a stable ancestor. The model remains responsible for bounds and unit sizes.
// The callback redraws synchronously and receives undefined for a scroll operation.
export function bindGrid(root, dispatch) {
  const events = new AbortController()
  const options = {signal: events.signal}
  let drag
  function send(grid, column, delta) {
    if (!delta || grid.matches('[aria-disabled=true],[aria-busy=true]')) return
    const focused = document.activeElement
    const key = grid.dataset.widget
    const row = focused.closest('[data-row-key]')?.dataset.rowKey
    const col = cellIndex(focused)
    dispatch(key,column,delta)
    if (!row || focused.isConnected) return
    const updated = root.querySelector('[role=grid][data-widget="'+key+'"]')
    const same = updated?.querySelector('[data-row-key="'+row+'"]')?.children[col]
    const target = same?.querySelector('[data-part]') ?? updated
    if (target === updated && target) target.tabIndex = -1
    target?.focus({preventScroll:true})
  }
  function cellIndex(target) {
    const cell = target.closest('[role=gridcell]')
    return cell ? Array.from(cell.parentNode.children).indexOf(cell) : -1
  }
  root.addEventListener('wheel',event=>{
    const grid = event.target.closest('[role=grid]')
    if (!grid || !event.deltaY || event.ctrlKey) return
    const rows = grid.querySelectorAll('[role=row]')
    const edge = event.deltaY < 0 ? rows[0] : rows[rows.length-1]
    const limit = event.deltaY < 0 ? '1' : grid.getAttribute('aria-rowcount')
    if (!edge || edge.getAttribute('aria-rowindex') === limit) return
    event.preventDefault()
    send(grid,undefined,Math.sign(event.deltaY))
  },{...options,passive:false})
  root.addEventListener('keydown',event=>{
    const grid=event.target.closest('[role=grid]')
    if (!grid) return
    const col=cellIndex(event.target)
    if(event.shiftKey && col>=0 && ['ArrowLeft','ArrowRight'].includes(event.key)){
      event.preventDefault()
      send(grid,col,event.key==='ArrowLeft'?-10:10)
    }
    if(['PageUp','PageDown'].includes(event.key)){
      event.preventDefault()
      send(grid,undefined,grid.children.length*(event.key==='PageUp'?-1:1))
    }
  },options)
  root.addEventListener('pointerdown',event=>{
    const cell=event.target.closest('[role=grid] [role=gridcell]')
    if(!cell || event.button!==0 || cell.getBoundingClientRect().right-event.clientX>8) return
    event.preventDefault()
    drag={grid:cell.closest('[role=grid]'),column:cellIndex(cell),x:event.clientX,id:event.pointerId}
    root.setPointerCapture(event.pointerId)
  },options)
  root.addEventListener('pointerup',event=>{
    if(drag?.id!==event.pointerId) return
    const start=drag
    drag=null
    send(start.grid,start.column,Math.round(event.clientX-start.x))
  },options)
  root.addEventListener('pointercancel',()=>{drag=null},options)
  return ()=>events.abort()
}
