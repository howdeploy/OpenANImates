// The only window is an offscreen surface. IPC stays on the parent's pipes.
'use strict'
process.stdout.write('OA-LOAD boot\n')
const {app, BrowserWindow, session} = require('electron')
const {join} = require('node:path')
const {mkdirSync} = require('node:fs')
const {createInterface} = require('node:readline')
const url = process.env.OPENANIMATES_LAMPA_URL || 'https://lampa.app/'
const tea = url === 'https://www.youtube.com/watch?v=cRm54SJxcao'
const phoneVideo = /^https:\/\/www\.youtube\.com\/watch\?v=[a-zA-Z0-9_-]{11}$/.test(url)
const width = 1280, height = 720
const data = tea ? join(__dirname,"tea-session") : phoneVideo && process.env.OPENANIMATES_PHONE_DATA_DIR ? process.env.OPENANIMATES_PHONE_DATA_DIR : join(app.getPath('appData'), 'OpenANImates', phoneVideo ? 'PhoneVideo' : 'Lampa')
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
let phoneHidden154=false
let phoneChange154=0
// Runs in the isolated world; no page-supplied strings or commands.
function mediaLayer154(hidden) {
  const state=globalThis.phoneMedia154 ??= {hidden:false,restart:new Set()}
  state.keepPaused ??= event => {
    const media=event.target
    if (state.hidden && media instanceof HTMLMediaElement && !media.paused) {
      state.restart.add(media)
      media.pause()
    }
  }
  document.addEventListener('play',state.keepPaused,true)
  state.hidden=hidden
  if (hidden) document.querySelectorAll('audio,video').forEach(media=>state.keepPaused({target:media}))
  else {
    for (const media of state.restart) if (media.isConnected && !media.ended) media.play().catch(()=>{})
    state.restart.clear()
  }
}
function phoneMedia154(web,hidden) {
  return web.executeJavaScriptInIsolatedWorld(196,[{code:'('+mediaLayer154.toString()+')('+hidden+')'}]).catch(()=>{})
}
function volume(web) {
  web.setAudioMuted(gain===0 || phoneHidden154)
  // The page can replace the player when the selected episode changes.
  web.executeJavaScriptInIsolatedWorld(197,[{code:
    'globalThis.tvGain='+gain/100+';'+
    'globalThis.tvApply ??= (e)=>{if(e instanceof HTMLMediaElement&&Math.abs(e.volume-globalThis.tvGain)>0.002)e.volume=globalThis.tvGain};'+
    'globalThis.tvPlay ??= (e)=>globalThis.tvApply(e.target);'+
    'document.addEventListener("play",globalThis.tvPlay,true);'+
    'document.addEventListener("loadedmetadata",globalThis.tvPlay,true);'+
    'globalThis.tvPoll ??= setInterval(()=>document.querySelectorAll("video,audio").forEach(globalThis.tvApply),500);'+
    'document.querySelectorAll("video,audio").forEach(globalThis.tvApply);'
  }]).catch(()=>{})
}
async function control(web,c) {
  if (stopped || web.isDestroyed()) return
  if(phoneVideo && process.env.OPENANI_QA_PHONE_TRACE && c.op==='mouse' && (c.kind==='mousePressed'||c.kind==='mouseReleased')){require('node:fs').appendFileSync(process.env.OPENANI_QA_PHONE_TRACE+'.clicks',JSON.stringify({at:Date.now(),kind:c.kind,x:c.x,y:c.y})+'\n')}
  if (c.op==='volume' && Number.isInteger(c.value)) {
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
  const profile=session.fromPartition(phoneVideo ? 'phone-video' : 'persist:lampa')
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
  if(phoneVideo && process.env.OPENANI_QA_PHONE_TRACE){
    const f=process.env.OPENANI_QA_PHONE_TRACE;
    const timer=setInterval(async()=>{
      if(stopped||web.isDestroyed())return clearInterval(timer);
      const q=await web.executeJavaScriptInIsolatedWorld(199,[{code:'(()=>{const v=document.querySelector("video"),r=v?.getBoundingClientRect(),b=document.querySelector(".ytp-progress-bar")?.getBoundingClientRect();if(!v||!r||!r.width)return null;return {t:v.currentTime,duration:v.duration,paused:v.paused,frames:v.getVideoPlaybackQuality().totalVideoFrames,ad:!!document.querySelector(".ad-showing"),vx:r.x+r.width*0.5,vy:r.y+r.height*0.45,bx:b&&b.width?b.x+b.width*0.25:r.x+r.width*0.25,by:b&&b.width?b.y+b.height*0.5:r.bottom-4}})()'}]).catch(()=>null);
      if(q)require('node:fs').appendFileSync(f,JSON.stringify({at:Date.now(),...q})+'\n');
    },400);
  }
  let cursor='pointer'
  web.on('cursor-changed',(_event,type)=>{
    const next=['hand','text','wait','grab','grabbing'].includes(type)?type:'pointer'
    if (cursor!==next && !stopped) {
      cursor=next
      process.stdout.write('OA-CURSOR '+cursor+'\n')
    }
  })
  // Lampa selects its desktop client by UA. This surface has only web APIs.
  if (!phoneVideo) web.setUserAgent(web.getUserAgent().replace(/\sElectron\/[^\s]+/gi,''))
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
  // Electron on Windows exposes process.stdin as an empty Readable
  // even when the parent passed an anonymous pipe. Read the inherited fd
  // directly instead; EOF is still the owner's shutdown signal.
  const input=process.platform==='win32' ? require('node:fs').createReadStream(null,{fd:0,autoClose:false}) : process.stdin
  input.on('error',()=>finish(7))
  const lines=createInterface({input, crlfDelay:Infinity})
  lines.on('close',()=>finish())
  lines.on('line',line=>{
    if (line.length>8192) return
    let cmd
    try {cmd=JSON.parse(line)} catch {return}
    // Slow pages only need the latest hover. Never merge across a click,
    // drag, wheel or keyboard event.
    if (phoneVideo && cmd?.op==='phone-layer154' && typeof cmd.active==='boolean') {
      move=null
      const hidden=!cmd.active
      const change=++phoneChange154
      // Silence even while a prior renderer command or page load is still pending.
      if (hidden && !stopped && !web.isDestroyed()) {
        phoneHidden154=true
        web.setAudioMuted(true)
      }
      queued=queued.then(async()=>{
        if (stopped || web.isDestroyed()) return
        if (hidden) {
          drawing=false; web.stopPainting()
          await phoneMedia154(web,true)
        } else {
          await phoneMedia154(web,false)
          if (change!==phoneChange154 || stopped || web.isDestroyed()) return
          phoneHidden154=false; volume(web)
          drawing=true; web.startPainting(); web.invalidate()
        }
      }).catch(()=>{})
      return
    }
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
  if (tea) {
    let started=false, checking=false
    const done=()=>{if(!stopped){drawing=false;process.stdout.write('OA-TEA-END\n')}}
    const teaTimer=setInterval(async()=>{
      if(stopped || web.isDestroyed()) return clearInterval(teaTimer)
      if(checking || web.isLoadingMainFrame())return
      checking=true
      try {
        const state=await web.executeJavaScriptInIsolatedWorld(198,[{code:'(()=>{const v=document.querySelector("video"); if(!v)return "loading"; if(document.querySelector(".ad-showing"))return "loading"; if(v.ended)return "end"; return !v.paused && v.currentTime>0.5?"playing":"loading"})()'}])
        if(state==='playing' && !started){started=true;process.stdout.write('OA-TEA-PLAY\n')}
        if(started && (state==='end'|| !web.getURL().includes("v=cRm54SJxcao"))) done()
      }catch{}finally{checking=false}
    },600)
    setTimeout(()=>{if(!started)done()},45000)
    setTimeout(()=>done(),540000)
  }
  web.on('dom-ready',()=>{
    if (phoneVideo && phoneHidden154) phoneMedia154(web,true)
    volume(web)
    if (phoneVideo) {
      try { focus() } catch {}
      return
    }
    web.insertCSS(
      '.selector:not([aria-disabled="true"]),button:not(:disabled),[role="button"],a[href]{cursor:pointer!important}'+
      '.selector:not([aria-disabled="true"]):hover{outline:2px solid #a6ffe0!important;outline-offset:-2px!important}'+
      '.selector:active,button:active{box-shadow:inset 0 0 0 3px #a6ffe0!important}'
    ).catch(()=>{})
    web.executeJavaScriptInIsolatedWorld(197,[{code:'('+pointerFeedback.toString()+')()'}]).catch(()=>{})
    try { focus() } catch {} // Retried on first input.
  })
  const markReady=()=>{
    if (stopped || sent || failed) return
    ready=true
    status('frame')
    if (drawing) { web.startPainting(); web.invalidate() }
  }
  web.on('did-navigate',(event,_url,http)=>{
    if (stopped || sent) return
    if ((event.responseCode ?? http)>=400) { failed=5; return }
    markReady()
  })
  // YouTube often replaces its top-level watch document while initializing.
  // A completed load can make a surface available after that replacement.
  if (phoneVideo) web.on('did-finish-load',markReady)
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
