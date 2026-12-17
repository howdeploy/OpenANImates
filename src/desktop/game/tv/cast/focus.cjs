// Private pipe to the TV profile only. No listener or access to existing browsers.
const {spawn} = require('node:child_process')
const {createInterface} = require('node:readline')
const [exe,...args] = process.argv.slice(1)
const chrome = spawn(exe, ['--remote-debugging-pipe', ...args], {
  stdio: ['ignore','ignore','ignore','pipe','pipe']
})
process.stdout.on('error',()=>{})
chrome.once('error', () => process.exit(1))
chrome.once('exit', () => process.exit(0))
chrome.once('spawn', () => process.stdout.write(chrome.pid+'\n'))
const [, , , tx, rx] = chrome.stdio
const pending = new Map()
let seq=0, buf='', title='', current, busy=false
tx.on('error', () => {})
rx.setEncoding('utf8')
rx.on('data', data => {
  const messages=(buf+data).split('\0')
  buf=messages.pop()
  for (const msg of messages) {
    if (!msg) continue
    const reply=JSON.parse(msg)
    if (reply.method==='Target.detachedFromTarget' && current && reply.params.sessionId===current.sessionId) {
      current=undefined
      buttons=0
      viewport(0,0)
    }
    pending.get(reply.id)?.(reply)
  }
})
function send(method,params={},sessionId) {
  return new Promise((resolve,reject) => {
    const id=++seq
    const timer=setTimeout(()=>{pending.delete(id); reject()},2000)
    pending.set(id, reply => {
      clearTimeout(timer)
      pending.delete(id)
      if (reply.error) reject()
      else resolve(reply.result)
    })
    tx.write(JSON.stringify({id,method,params,sessionId})+'\0')
  })
}
let buttons=0, failed=0
// Never replay a click on timeout. A lost session is reattached on the next poll.
function dispatch(method,params,sessionId,ack) {
  send(method,params,sessionId).then(()=>{
    if (current?.sessionId!==sessionId) return
    if (ack) process.stdout.write(ack+'\n')
  },()=>{
    if (current?.sessionId!==sessionId) return
    process.stdout.write('input-error\n')
    failed++
    if (failed>=2) sync()
  })
}
function mouse([x,y,pressed,held,wheel]) {
  if (!current) return
  const {sessionId}=current
  const event=(type,more={})=>dispatch('Input.dispatchMouseEvent',{type,x,y,buttons,...more},sessionId,
    type==='mouseReleased'?more.button:type==='mouseWheel'?'wheel':null)
  event('mouseMoved',{button:buttons&1?'left':buttons&2?'right':'none'})
  for (const [bit,button] of [[1,'left'],[2,'right']]) {
    if (pressed&bit && !(buttons&bit)) {
      buttons|=bit
      event('mousePressed',{button,clickCount:1})
    }
    if (!(held&bit) && buttons&bit) {
      buttons&=~bit
      event('mouseReleased',{button,clickCount:1})
    }
  }
  if (wheel) event('mouseWheel',{deltaX:0,deltaY:-wheel})
}
function viewport(width,height,x=0,y=0,w=0,h=0) {
  process.stdout.write(JSON.stringify([width,height,x,y,w,h])+'\n')
}
async function sync() {
  if (busy || (!title && !current)) return
  busy=true
  try {
    let targetId, youtube=false
    if (title) {
      const {targetInfos}=await send('Target.getTargets')
      const pages=targetInfos.filter(t=>t.type==='page' && !t.subtype)
      const matches=pages.filter(t=>t.title && (title===t.title || title.startsWith(t.title+' - ') || title.startsWith(t.title+' – ')))
      if (pages.length===1) targetId=pages[0].targetId
      else if (matches.length===1) targetId=matches[0].targetId
      const url=pages.find(t=>t.targetId===targetId)?.url || ''
      youtube=/^https:\/\/(?:[a-z0-9-]+\.)*youtube\.com\//i.test(url) || (testPlayer && url.startsWith('file:'))
    }
    if (current && (current.targetId!==targetId || failed>=2)) {
      const {sessionId}=current
      if(current.youtube) await inspectPlayer(current,'stop').catch(()=>{})
      if (buttons) mouse([-1,-1,0,0,0])
      viewport(0,0)
      current=undefined
      failed=0
      try {
        await send('Emulation.setFocusEmulationEnabled',{enabled:false},sessionId)
      } finally {
        await send('Target.detachFromTarget',{sessionId})
      }
      process.stdout.write('released\n')
    }
    if (targetId && title && !current) {
      const {sessionId}=await send('Target.attachToTarget',{targetId,flatten:true})
      try {
        await send('Emulation.setFocusEmulationEnabled',{enabled:true},sessionId)
        failed=0
        current={sessionId,targetId,youtube}
      } catch {
        await send('Target.detachFromTarget',{sessionId}).catch(()=>{})
      }
    }
    if (current) {
      current.youtube=youtube
      if(youtube && await inspectPlayer(current,'read')) return
      const {cssLayoutViewport:v}=await send('Page.getLayoutMetrics',{},current.sessionId)
      viewport(v.clientWidth,v.clientHeight)
    }
  } catch {if(current) failed++; viewport(0,0)} finally {busy=false}
}
const input=createInterface({input:process.stdin})
input.on('line',line=>{
  const msg=JSON.parse(line)
  if (Array.isArray(msg)) mouse(msg)
  else if (msg.fullscreen && current) {
    if(current.youtube) {
      inspectPlayer(current,'toggle').then(rect=>{
        if(rect) process.stdout.write((rect[4]>0?'expanded':'restored')+'\n')
        else process.stdout.write('input-error\n')
      }).catch(()=>process.stdout.write('input-error\n'))
      return
    }
    const key={key:'f',code:'KeyF',windowsVirtualKeyCode:70,nativeVirtualKeyCode:70}
    for (const type of ['keyDown','keyUp']) dispatch('Input.dispatchKeyEvent',{type,...key},current.sessionId,type==='keyUp'?'keyf':null)
  }
  else if (typeof msg!=='string') return
  else if (msg!==title) {title=msg;sync()}
})
// Keep the pipe alive until the user closes Chrome. Dropping it would close the browser.
input.on('close',()=>{title='';sync()})
setInterval(sync,500)
