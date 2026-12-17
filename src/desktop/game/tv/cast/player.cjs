// Runs in a private Chromium world. Only viewport and player bounds leave the page.
function playerBounds(action) {
  const name='__openanimatesTv'
  let state=globalThis[name]
  if (action==='stop') {state?.stop();return}
  const video=document.querySelector('#movie_player video')
  const player=video?.closest('#movie_player')
  if (!player || document.fullscreenElement) {
    state?.stop()
    return null
  }
  if (!state || state.player!==player) {
    state?.stop()
    const controller=new AbortController()
    state=globalThis[name]={
      player,expanded:false,
      stop(){controller.abort();clearTimeout(this.timer);delete globalThis[name]},
      toggle(){
        this.expanded=!this.expanded
        if(this.expanded) player.scrollIntoView({block:'center',behavior:'instant'})
      }
    }
    const listen=(kind,fn)=>window.addEventListener(kind,fn,{capture:true,signal:controller.signal})
    listen('click',e=>{
      const button=e.target.closest?.('.ytp-fullscreen-button')
      if(!button || !player.contains(button) || document.fullscreenElement) return
      e.stopImmediatePropagation()
      e.preventDefault()
      state.toggle()
    })
    listen('keydown',e=>{
      if(e.key==='Escape') state.expanded=false
      if(e.code!=='KeyF' || e.ctrlKey || e.altKey || e.metaKey || e.repeat ||
        e.target.closest?.('input,textarea,[contenteditable=true]')) return
      e.stopImmediatePropagation()
      e.preventDefault()
      state.toggle()
    })
    listen('yt-navigate-start',()=>state.stop())
  }
  clearTimeout(state.timer)
  state.timer=setTimeout(()=>state.stop(),4000)
  if(action==='toggle') state.toggle()
  const r=player.getBoundingClientRect()
  if(r.width<80 || r.height<45) return null
  if(r.top< -2 || r.bottom>innerHeight+2 || r.left< -2 || r.right>innerWidth+2) state.expanded=false
  return [innerWidth,innerHeight,...(state.expanded?[r.left,r.top,r.width,r.height]:[0,0,0,0])]
}
async function inspectPlayer(target,action) {
  if(!target.youtube) return null
  const {sessionId}=target
  if(!target.world){
    const {frameTree}=await send('Page.getFrameTree',{},sessionId)
    const {executionContextId}=await send('Page.createIsolatedWorld',{
      frameId:frameTree.frame.id,worldName:'OpenANImates TV'
    },sessionId)
    target.world=executionContextId
  }
  try {
    const {result}=await send('Runtime.evaluate',{
      contextId:target.world,returnByValue:true,
      expression:'('+playerBounds.toString()+')('+JSON.stringify(action)+')'
    },sessionId)
    if(!Array.isArray(result.value) || result.value.length!==6) return null
    if(target===current) viewport(...result.value)
    return result.value
  } catch { target.world=undefined;return null }
}
