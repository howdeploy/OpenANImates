import {randomBytes} from 'node:crypto';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {readFile,writeFile,mkdir,access} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {makeServer} from './server.mjs';
import {converse,speak,probe} from './realtime.mjs';
import {localSpeech} from './audio.mjs';

const root=fileURLToPath(new URL('../../',import.meta.url));
const dev=join(root,'target','room-dev');
const dir=join(process.env.APPDATA,'OpenANImates');
const local=process.argv.includes('--local-voice');
const test=process.argv.includes('--test-turn');
const desktop=process.argv.includes('--desktop');
const profile=test?join(root,'target','live-probe.json'):join(dir,desktop?'profile-codex-pc.json':'profile-codex-vr.json');
const token=randomBytes(32).toString('hex');
const base='http://127.0.0.1:17843/v1';
const server=makeServer({token,converse,speak,local});
async function launch(){
  const exe=join(dev,test?'openanimates.exe':'openanimates-desktop.exe');
  await access(exe);
  await mkdir(dir,{recursive:true});
  const source=join(dir,desktop?'profile.json':'profile-vr.json');
  const settings=test?{}:JSON.parse((await readFile(source,'utf8').catch(e=>{
    if(e.code==='ENOENT') return '{}';
    throw e;
  })).replace(/^\uFEFF/,''));
  if(desktop) settings.window_mode='game';
  Object.assign(settings,{harness:'http',model:'codex-live',endpoint:base+'/chat/completions',streaming:false});
  settings.dsh={...settings.dsh,runtime:'path'};
  settings.speech={...settings.speech,stt_engine:'http',stt_url:base+'/audio/transcriptions',stt_model:'codex-live',
    tts_engine:'http',tts_url:base+'/audio/speech',tts_model:'codex-live',voice:'sol',speak_replies:true};
  try{await writeFile(profile,JSON.stringify(settings,null,2),{flag:test?'w':'wx'});}
  catch(e){if(e.code!=='EEXIST')throw e;}
  await probe();
  server.listen(17843,'127.0.0.1');
  await once(server,'listening');
  console.log('Codex connected. '+(local?'GigaAM + Windows speech':'GPT Live via WebRTC'));
  const env={...process.env,OPENANIMATES_PROFILE:profile,OPENANIMATES_ROOM_DIR:join(root,'src','desktop','game'),
    OPENANIMATES_LIVE_TOKEN:token,OPENANIMATES_VR:desktop?'0':'1'};
  const args=[];
  if(test){
    const sample=join(root,'target','live-probe.wav');
    await writeFile(sample,await localSpeech('Сколько будет два плюс два?',AbortSignal.timeout(10000)));
    args.push('probe-turn',profile,'--wav',sample);
  }
  const game=spawn(exe,args,{cwd:root,env,stdio:'inherit',windowsHide:test});
  const [code]=await once(game,'exit');
  process.exitCode=code??1;
}
try{await launch()} catch(e){console.error('Launch failed:',e.message);process.exitCode=1}
finally{server.close();server.closeAllConnections()}
