import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {mkdtemp,readFile,writeFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
const exec=promisify(execFile);

// The game's HTTP STT contract sends mono PCM16 WAV. Skip non-audio RIFF chunks.
export function pcm24(wav){
  if(wav.toString('ascii',0,4)!=='RIFF'||wav.toString('ascii',8,12)!=='WAVE') throw Error('Expected WAV');
  let rate;
  for(let i=12;i+8<=wav.length;){
    const tag=wav.toString('ascii',i,i+4), n=wav.readUInt32LE(i+4);
    i+=8;
    if(i+n>wav.length) throw Error('Truncated WAV');
    if(tag==='fmt '&&n>=16 && wav.readUInt16LE(i)===1 && wav.readUInt16LE(i+2)===1 && wav.readUInt16LE(i+14)===16)
      rate=wav.readUInt32LE(i+4);
    if(tag==='data'&&rate>=8000&&rate<=96000&&n>=2&&!(n%2)&&n<=rate*120){
      const samples=Math.floor(n*12000/rate);
      const out=Buffer.alloc(samples*2);
      for(let j=0;j<samples;j++){
        const t=j*rate/24000, k=Math.floor(t), a=wav.readInt16LE(i+2*k), b=wav.readInt16LE(i+Math.min(n-2,2*k+2));
        out.writeInt16LE(Math.round(a+(b-a)*(t-k)),2*j);
      }
      return out;
    }
    i+=n+(n%2);
  }
  throw Error('Expected mono PCM16 up to 60 seconds');
}

export function asWav(pcm,rate=24000){
  if(!pcm?.length||pcm.length%2)throw Error('Missing PCM16 audio');
  const h=Buffer.alloc(44);
  h.write('RIFF');h.writeUInt32LE(pcm.length+36,4);h.write('WAVEfmt ',8);
  h.writeUInt32LE(16,16);h.writeUInt16LE(1,20);h.writeUInt16LE(1,22);
  h.writeUInt32LE(rate,24);h.writeUInt32LE(2*rate,28);h.writeUInt16LE(2,32);
  h.writeUInt16LE(16,34);h.write('data',36);h.writeUInt32LE(pcm.length,40);
  return Buffer.concat([h,pcm]);
}

export async function localTranscript(wav,signal){
  const dir=await mkdtemp(join(tmpdir(),'oa-stt-'));
  try{
    const audio=join(dir,'capture.wav'), result=join(dir,'words.txt');
    await writeFile(audio,wav);
    const exe=process.env.OPENANIMATES_VR_GIGASTT||join(process.env.LOCALAPPDATA,'OpenANImates','gigastt-2.23.0','gigastt.exe');
    await exec(exe,['transcribe','--offline','--format','txt','--output',result,audio],{windowsHide:true,signal,timeout:30000});
    const text=(await readFile(result,'utf8')).trim();
    if(!text) throw Error('Empty transcript');
    return text;
  }finally{await rm(dir,{recursive:true,force:true});}
}

export async function localSpeech(text,signal){
  const script=fileURLToPath(new URL('./speech.ps1',import.meta.url));
  const child=exec('powershell.exe',['-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',script],
    {signal,windowsHide:true,timeout:30000,encoding:'buffer',maxBuffer:16*1024*1024});
  child.child.stdin.on('error',()=>{});
  child.child.stdin.end(Buffer.from(text).toString('base64'));
  return (await child).stdout;
}
