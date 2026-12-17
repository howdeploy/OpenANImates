// The only window is an offscreen surface. IPC stays on the parent's pipes.
'use strict'
process.stdout.write('OA-LOAD boot\n')
const {app, BrowserWindow, session} = require('electron')
const {join} = require('node:path')
const {mkdirSync} = require('node:fs')
const {createInterface} = require('node:readline')
const url = process.env.OPENANIMATES_LAMPA_URL || 'https://lampa.app/'
const width = 1280, height = 720
const data = join(app.getPath('appData'), 'OpenANImates', 'Lampa')
mkdirSync(data, {recursive:true, mode:0o700})
app.setPath('userData', data)
app.setPath('sessionData', data)
app.commandLine.appendSwitch('force-device-scale-factor','1')
// The game consumes CPU bitmaps. Avoid GPU readback from a hidden Wayland surface.
if (process.platform==='linux') app.disableHardwareAcceleration()
app.enableSandbox()
let win, stopped = false, drawing = true, busy = false, dirty = false
let gain = Math.min(100, Math.max(0, Number(process.argv.at(-1)) || 0))
function finish(code=0) {
  if (stopped) return
  stopped = true
  if (win && !win.isDestroyed()) {
    win.webContents.session.flushStorageData()
    win.destroy()
  }
  app.exit(code)
}
process.stdout.on('error', () => finish())
app.on('window-all-closed', () => finish())

const keys = {ArrowUp:38, ArrowDown:40, ArrowLeft:37, ArrowRight:39,
  Enter:13, Backspace:8, Escape:27, Space:32, Tab:9, Delete:46}
let lastKey = 0
// Feedback stays inside the offscreen document. Only the real page can
// acknowledge a selector; never follow a mouse click with a second Enter.
function pointerFeedback() {
  const flash = event => {
    const node=event.target
    if (!(node instanceof Element)) return
    const control=event.type==='hover:enter' ? node : node.closest('button,a[href],input,select,[role="button"]')
    if (!control || (event.type==='click' && control.closest('.selector'))) return
    control.animate([
      {outline:'3px solid #aaffdf',outlineOffset:'-3px',boxShadow:'inset 0 0 0 60vmax #72e8c64d'},
      {outline:'3px solid transparent',outlineOffset:'-3px',boxShadow:'inset 0 0 0 60vmax transparent'}
    ], {duration:260,easing:'ease-out'})
  }
  document.addEventListener('hover:enter',flash,true)
  document.addEventListener('click',flash,true)
}
let sink = '', pan = null
// Runs in the isolated renderer world. Do not pipe cross-origin streams
// through WebAudio: browsers can silently replace them with silence.
function mixMedia(gain, sink, pan) {
  globalThis.tvGain = gain
  globalThis.tvSink = sink
  globalThis.tvPan = pan
  globalThis.tvApply ??= async e => {
    if (!(e instanceof HTMLMediaElement)) return
    e.volume = globalThis.tvGain
    if (globalThis.tvPan !== null && !e.tvPanner && e.currentSrc) {
      try {
        const url = new URL(e.currentSrc)
        if (url.origin === location.origin && ['blob:', 'https:', 'http:'].includes(url.protocol)
            && 'setSinkId' in AudioContext.prototype) {
          const ctx = globalThis.tvCtx ??= new AudioContext()
          if (ctx.state === 'suspended') await ctx.resume()
          if (ctx.state === 'running' && !e.tvPanner) {
            const panner = ctx.createStereoPanner()
            panner.connect(ctx.destination)
            ctx.createMediaElementSource(e).connect(panner)
            e.tvPanner = panner
            e.tvRequested = undefined
          }
        }
      } catch {}
    }
    const panner = e.tvPanner
    const output = panner ? panner.context : e
    if (panner) panner.pan.setTargetAtTime(globalThis.tvPan ?? 0, output.currentTime, .035)
    const target = globalThis.tvSink
    if (!output.setSinkId || output.tvRequested === target) return
    if (!target && !output.sinkId) { output.tvRequested = ''; return }
    output.tvRequested = target
    try {
      const dev = target && (await navigator.mediaDevices.enumerateDevices()).find(d=>d.kind==='audiooutput'&&d.label===target)
      if (target === globalThis.tvSink) await output.setSinkId(dev?.deviceId || '')
    } catch { output.tvRequested = undefined }
  }
  globalThis.tvPlay ??= e => globalThis.tvApply(e.target)
  document.addEventListener('play',globalThis.tvPlay,true)
  document.querySelectorAll('video,audio').forEach(globalThis.tvApply)
}
function volume(web) {
  web.setAudioMuted(gain===0)
  const args = JSON.stringify([gain/100,sink,pan])
  web.executeJavaScriptInIsolatedWorld(197,[{code:'('+mixMedia.toString()+')(...'+args+')'}]).catch(()=>{})
}
async function control(web,c) {
  if (stopped || web.isDestroyed()) return
  if (c.op==='pan') {
    pan = Number.isInteger(c.value) ? Math.min(1, Math.max(-1, c.value / 100)) : null
    volume(web)
  } else if (c.op==='sink') {
    sink=typeof c.name==='string'?c.name:''
    volume(web)
  } else if (c.op==='volume' && Number.isInteger(c.value)) {
    gain=Math.min(100,Math.max(0,c.value))
    volume(web)
  } else if (c.op==='paint' && drawing!==c.value) {
    drawing=c.value
    if (drawing) { web.startPainting(); web.invalidate() }
    else web.stopPainting()
  } else if (c.op==='key' && Object.hasOwn(keys,c.key)) {
    const key={key:c.key==='Space'?' ':c.key,code:c.key,
      windowsVirtualKeyCode:keys[c.key],nativeVirtualKeyCode:keys[c.key]}
    await web.debugger.sendCommand('Input.dispatchKeyEvent',{type:'keyDown',...key,
      ...(c.key==='Space'?{text:' '}:{})})
    await web.debugger.sendCommand('Input.dispatchKeyEvent',{type:'keyUp',...key})
    lastKey=Date.now()
  } else if (c.op==='text' && typeof c.value==='string') {
    await web.debugger.sendCommand('Input.insertText',{text:c.value.slice(0,512)})
  } else if (c.op==='mouse' && Number.isFinite(c.x) && Number.isFinite(c.y)) {
    const x=Math.max(-1,Math.min(width-1,c.x)), y=Math.max(-1,Math.min(height-1,c.y))
    const send = event => web.debugger.sendCommand('Input.dispatchMouseEvent',{x,y,pointerType:'mouse',...event})
    if (c.kind==='wheel') {
      await send({type:'mouseWheel',deltaX:c.dx,deltaY:c.dy,buttons:c.down?1:0})
    } else if (['mouseMoved','mousePressed','mouseReleased'].includes(c.kind)) {
      const click=c.kind!=='mouseMoved'
      if (c.kind==='mousePressed') {
        // Lampa suppresses mouse activation for 200 ms after keyboard navigation.
        const remaining=205-(Date.now()-lastKey)
        if (remaining>0 && remaining<=205) await new Promise(resolve=>setTimeout(resolve,remaining))
        await send({type:'mouseMoved',button:'none',buttons:0})
      }
      await send({type:c.kind,button:click||c.down?'left':'none',buttons:c.down?1:0,clickCount:click?1:0})
    }
  }
}

app.whenReady().then(async()=>{
  process.stdout.write('OA-LOAD window\n')
  if (process.platform==='darwin') app.dock.hide()
  const profile=session.fromPartition('persist:lampa')
  profile.setPermissionRequestHandler((_contents,_permission,answer)=>answer(false))
  profile.setPermissionCheckHandler(()=>false)
  profile.on('will-download',event=>event.preventDefault())
  win=new BrowserWindow({width,height,show:false,frame:false,useContentSize:true,
    backgroundColor:'#101219',skipTaskbar:true,
    webPreferences:{session:profile,offscreen:true,backgroundThrottling:false,
      sandbox:true,contextIsolation:true,nodeIntegration:false,webviewTag:false,
      webSecurity:true,allowRunningInsecureContent:false,navigateOnDragDrop:false,
      autoplayPolicy:'no-user-gesture-required'}})
  const web=win.webContents
  let cursor='pointer'
  web.on('cursor-changed',(_event,type)=>{
    const next=['hand','text','wait','grab','grabbing'].includes(type)?type:'pointer'
    if (cursor!==next && !stopped) {
      cursor=next
      process.stdout.write('OA-CURSOR '+cursor+'\n')
    }
  })
  // Lampa selects its desktop client by UA. This surface has only web APIs.
  web.setUserAgent(web.getUserAgent().replace(/\sElectron\/[^\s]+/gi,''))
  web.setWindowOpenHandler(()=>({action:'deny'}))
  const restrict=(event,destination)=>{
    try { if (new URL(event.url ?? destination).origin===new URL(url).origin) return } catch {}
    event.preventDefault()
  }
  web.on('will-navigate',restrict)
  web.on('will-redirect',(event,destination,_same,main)=>{if (event.isMainFrame ?? main) restrict(event,destination)})
  web.on('render-process-gone',()=>finish(3))
  web.setFrameRate(30)
  let ready=false, sent=false, failed=0
  function publish(image) {
    if (stopped || failed || !ready || !drawing || !image || image.isEmpty()) return
    if (busy) { dirty=true; return }
    const size=image.getSize()
    if (size.width!==width || size.height!==height) image=image.resize({width,height})
    const pixels=image.toBitmap()
    if (pixels.length!==width*height*4) { finish(4); return }
    if (!sent) {
      // Discard the compositor clear and the site's solid splash background.
      const first=pixels.readUInt32LE(0)
      let i=4
      while (i<pixels.length && pixels.readUInt32LE(i)===first) i+=4*31
      if (i>=pixels.length) return
      sent=true
    }
    busy=true
    process.stdout.write('OA-TV\n')
    process.stdout.write(pixels,()=>{
      busy=false
      if (dirty && !stopped && drawing) {dirty=false;web.invalidate()}
    })
  }
  web.on('paint',(_event,_dirty,image)=>publish(image))
  // Native input needs a focused top-level window. This private session only
  // targets the offscreen page. No remote debugging port or host input.
  const focus=()=>{
    if (!web.debugger.isAttached()) web.debugger.attach()
    web.debugger.sendCommand('Emulation.setFocusEmulationEnabled',{enabled:true}).catch(()=>{})
  }
  let queued=Promise.resolve(), move=null
  const lines=createInterface({input:process.stdin, crlfDelay:Infinity})
  lines.on('close',()=>finish())
  lines.on('line',line=>{
    if (line.length>8192) return
    let cmd
    try {cmd=JSON.parse(line)} catch {return}
    // Slow pages only need the latest hover. Never merge across a click,
    // drag, wheel or keyboard event.
    const hover=cmd?.op==='mouse' && cmd.kind==='mouseMoved' && !cmd.down
    if (hover && move) {move.cmd=cmd;return}
    const packet={cmd}
    move=hover?packet:null
    queued=queued.then(()=>{
      if (move===packet) move=null
      const {cmd}=packet
      if (['mouse','key','text'].includes(cmd?.op) && !web.debugger.isAttached()) focus()
      return control(web,cmd)
    }).catch(()=>{})
  })
  // A local Lampac, a first-run wizard and the hosted app have different DOMs.
  // Show the first real paint even when a bundle, poster or CDP command stalls.
  const status=stage=>{
    if (!stopped && !sent) process.stdout.write('OA-LOAD '+stage+'\n')
  }
  web.on('dom-ready',()=>{
    volume(web)
    web.insertCSS(
      '.selector:not([aria-disabled="true"]),button:not(:disabled),[role="button"],a[href]{cursor:pointer!important}'+
      '.selector:not([aria-disabled="true"]):hover{outline:2px solid #a6ffe0!important;outline-offset:-2px!important}'+
      '.selector:active,button:active{box-shadow:inset 0 0 0 3px #a6ffe0!important}'
    ).catch(()=>{})
    web.executeJavaScriptInIsolatedWorld(197,[{code:'('+pointerFeedback.toString()+')()'}]).catch(()=>{})
    try { focus() } catch {} // Retried on first input.
  })
  web.on('did-navigate',(event,_url,http)=>{
    if (stopped || sent) return
    if ((event.responseCode ?? http)>=400) { failed=5; return }
    ready=true
    status('frame')
    if (drawing) { web.startPainting(); web.invalidate() }
  })
  const bundle=details=>{
    if (sent || details.resourceType!=='script') return false
    const script=new URL(details.url)
    return script.origin===new URL(url).origin && /\/app(?:\.min)?\.js$/.test(script.pathname)
  }
  profile.webRequest.onErrorOccurred(d=>{if (bundle(d) && d.error!=='net::ERR_ABORTED') failed=8})
  profile.webRequest.onCompleted(d=>{if (bundle(d) && d.statusCode>=400) failed=8})
  const delay=ms=>new Promise(resolve=>setTimeout(resolve,ms))
  let capturing=false
  for (let attempt=0;attempt<2 && !stopped;attempt++) {
    failed=0
    ready=false
    status(attempt?'retry':'page')
    web.loadURL(url).catch(error=>{
      if (!stopped && !sent && error.code!=='ERR_ABORTED' && error.errno!==-3) failed=5
    })
    for (let n=0;n<65 && !failed && !sent && !stopped;n++) {
      await delay(350)
      if (!ready || sent || stopped || failed || !drawing) continue
      web.invalidate()
      if (capturing || n%3) continue
      capturing=true
      web.capturePage(undefined,{stayHidden:true})
        .then(image=>{if (!sent) publish(image)})
        .catch(()=>{}).finally(()=>{capturing=false})
    }
    if (sent || stopped) return
    ready=false
    web.stop()
    if (!attempt) await delay(900)
  }
  finish(failed || 6)
}).catch(()=>finish(2))
