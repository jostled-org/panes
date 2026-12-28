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
