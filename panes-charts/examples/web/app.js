import init, { Board } from './charts_web.js'
import { bindWidgets } from './widgets.js'
await init()
const board = new Board()
const styles = document.createElement("style")
styles.textContent = board.style()
document.head.append(styles)
const get = id => document.getElementById(id)
const gallery = get('gallery')
const panel = get('dashboard')
const mode = get('layout')
const readout = get('readout')
const card = i => gallery.querySelector('[data-chart="' + i + '"] svg[tabindex]')
const chartAt = element => element.closest('[data-chart]')?.dataset.chart
function render() {
  const active = document.activeElement
  const index = chartAt(active)
  const control = active.closest('[data-widget]')?.dataset.widget
  const inPanel = panel.contains(active)
  const width = (gallery.clientWidth+12)/Math.max(1, Math.floor((gallery.clientWidth+12)/332))-14
  gallery.innerHTML = board.render(width,mode.value === "WASM")
  panel.innerHTML = board.dashboard(panel.clientWidth,mode.value === 'WASM')
  const [start,end,live] = board.range()
  get('start').value = start
  get('end').value = end
  get('mode').textContent = live ? 'Live' : 'Fixed'
  const restore = inPanel ? panel.querySelector(control ? 'input' : 'svg') : card(index)
  restore?.focus({preventScroll:true})
}
function send(action,a=0,b=0) {
  try {
    board.command(action,a,b)
    if(action === 'theme') document.documentElement.classList.toggle('light')
    render()
  } catch(error) {readout.textContent = String(error)}
}
function inspect(index,action,x=0,y=0) {
  try {
    const text=board.inspect(index,action,x,y)
    if(text || action === 'clear') readout.textContent=text
    if(action !== 'hover') render()
  } catch(error) {readout.textContent=String(error)}
}
document.querySelector('form').onsubmit = e => {
  e.preventDefault()
  send('absolute',get('start').valueAsNumber,get('end').valueAsNumber)
}
document.querySelectorAll('[data-action]').forEach(button => {
  button.onclick=()=>send(button.dataset.action,Number(button.dataset.step || 0))
})
mode.onchange = render
bindWidgets(panel,(key)=>{if(key==='11') send('filter')})
let drag
function point(e) {
  const svg=e.target.closest('article svg[tabindex],#dashboard div svg[tabindex]')
  if (!svg) return
  const r=svg.getBoundingClientRect()
  return {svg,index:Number(chartAt(svg) ?? 10),x:(e.clientX-r.x)/r.width,y:(e.clientY-r.y)/r.height}
}
document.addEventListener('pointerdown', e=>{
  const p=point(e)
  if(!p) return
  p.svg.focus({preventScroll:true})
  drag=p
  p.svg.setPointerCapture(e.pointerId)
})
document.addEventListener('pointercancel',()=>{drag=null})
document.addEventListener('pointerup',e=>{
  const p=point(e), start=drag
  drag=null
  if(!start || !p) return
  if(p.index===9 && Math.abs(start.x-p.x)>0.005) return send('drag',start.x,p.x)
  inspect(p.index,e.pointerType==='touch'?'touch':'pointer',p.x,p.y)
})
document.addEventListener('pointermove',e=>{
  const p=point(e)
  if(!drag && p && e.pointerType==='mouse') inspect(p.index,'hover',p.x,p.y)
})
document.addEventListener('keydown',e=>{
  if(!e.target.matches('svg')) return
  const index=Number(chartAt(e.target) ?? 10)
  const action={ArrowRight:'next',ArrowLeft:'previous',Enter:'select',Escape:'clear'}[e.key]
  if(!action) return
  e.preventDefault()
  if(index===9 && e.key.startsWith('Arrow')) return send(e.shiftKey?'start':e.altKey?'end':'pan',action==='next'?1:-1)
  inspect(index,action)
})
window.addEventListener('resize',render)
await document.fonts.ready
render()
