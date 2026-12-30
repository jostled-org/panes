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
    const grid = event.target.closest('[role=grid][data-widget]')
    if (!grid || !event.deltaY || event.ctrlKey) return
    const rows = grid.querySelectorAll('[role=row]')
    const edge = event.deltaY < 0 ? rows[0] : rows[rows.length-1]
    const limit = event.deltaY < 0 ? '1' : grid.getAttribute('aria-rowcount')
    if (!edge || edge.getAttribute('aria-rowindex') === limit) return
    event.preventDefault()
    send(grid,undefined,Math.sign(event.deltaY))
  },{...options,passive:false})
  root.addEventListener('keydown',event=>{
    const grid=event.target.closest('[role=grid][data-widget]')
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
    const cell=event.target.closest('[role=grid][data-widget] [role=gridcell]')
    if(!cell || event.button!==0 || cell.getBoundingClientRect().right-event.clientX>8) return
    event.preventDefault()
    drag={grid:cell.closest('[role=grid][data-widget]'),column:cellIndex(cell),x:event.clientX,id:event.pointerId}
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

// Bind one stable panel container. The host redraws its grid synchronously.
// All identities cross the JS boundary as decimal strings.
export function bindVirtualGrid(panel, dispatch) {
  const controller = new AbortController()
  const options = {signal: controller.signal}
  const grid = () => panel.querySelector('[data-virtual-grid]')
  function send(view, action) {
    const key = view.dataset.virtualGrid
    const restore = view === document.activeElement
    dispatch(key, action)
    const next = grid()
    if (restore && next?.dataset.virtualGrid === key && !view.isConnected) {
      next.focus({preventScroll:true})
    }
  }
  function activate(view, cell) {
    if (!cell || !view.contains(cell) || !cell.matches('[role=gridcell]')) return
    send(view,{type:'activate',row:cell.dataset.row,column:cell.dataset.column})
  }
  panel.addEventListener('click', event => {
    const view = event.target.closest('[data-virtual-grid]')
    if (!view || event.defaultPrevented) return
    view.focus({preventScroll:true})
    activate(view,event.target.closest('[role=gridcell]'))
  }, options)
  panel.addEventListener('keydown', event => {
    const view = event.target.closest('[data-virtual-grid]')
    if (!view || event.defaultPrevented || event.isComposing || event.metaKey || event.altKey || event.shiftKey) return
    if (!event.ctrlKey && ['Enter',' '].includes(event.key)) {
      event.preventDefault()
      const active = view.getAttribute('aria-activedescendant')
      activate(view, active && document.getElementById(active))
      return
    }
    const key = event.ctrlKey ? ({Home:'First',End:'Last'})[event.key] : event.key
    if (!['ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Home','End','First','Last','PageUp','PageDown'].includes(key)) return
    event.preventDefault()
    send(view,{type:'navigate',key})
  }, options)
  panel.addEventListener('wheel', event => {
    const view = event.target.closest('[data-virtual-grid]')
    if (!view || event.defaultPrevented || event.ctrlKey || !(event.deltaX || event.deltaY)) return
    event.preventDefault()
    send(view,{type:'scroll',rows:Math.sign(event.deltaY),columns:Math.sign(event.deltaX)})
  }, {...options,passive:false})
  const observer = new ResizeObserver(([entry]) => {
    const view = grid()
    const {width,height} = entry.contentRect
    if (view) send(view,{type:'resize',width,height})
  })
  observer.observe(panel)
  return () => {
    observer.disconnect()
    controller.abort()
  }
}
