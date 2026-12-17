import test from 'node:test';
import assert from 'node:assert/strict';
import {once} from 'node:events';
import {makeServer} from './server.mjs';
import {asWav,pcm24} from './audio.mjs';

const token='a'.repeat(48);
async function fixture(t,converse){
  const server=makeServer({token,converse,speak(){throw Error('Must reuse the actual live reply')}});
  t.after(()=>server.close());
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  return (path,body,headers={})=>fetch('http://127.0.0.1:'+server.address().port+'/v1/'+path,{
    method:'POST',headers:{authorization:'Bearer '+token,...headers},body:body instanceof FormData?body:JSON.stringify(body)
  });
}
test('resample mono WAV and reject damaged lengths',()=>{
  const wav=asWav(Buffer.alloc(32000),16000);
  assert.equal(pcm24(wav).length,48000);
  assert.throws(()=>pcm24(wav.subarray(0,-1)));
});
test('voice to room tool, transcript, original audio and one-use turn',async t=>{
  const audio=Buffer.alloc(48000,3);
  const post=await fixture(t,async({pcm,tools,onTool})=>{
    assert.deepEqual(pcm,audio);
    assert.deepEqual(tools.map(t=>t.name),['apartment_state']);
    assert.equal(await onTool('apartment_state',{}),'{"ok":true}');
    return {text:'Да. Спасибо!',transcript:'Ты здесь?',pcm:audio};
  });
  const form=new FormData();
  form.set('model','codex-live');form.set('file',new Blob([asWav(audio)]),'input.wav');
  const {text}=await (await post('audio/transcriptions',form)).json();
  const body={model:'codex-live',messages:[{role:'user',content:text}],tools:[{name:'apartment_state'},{name:'unknown'}]};
  const {tool}=await (await post('chat/completions',body)).json();
  assert.equal(tool.name,'apartment_state');
  const resume={resume:tool.id,result:{ok:true}};
  const final=await (await post('chat/completions',resume)).json();
  assert.equal(final.transcript,'Ты здесь?');
  const response=await post('audio/speech',{input:final.choices[0].message.content,model:body.model});
  assert.deepEqual(Buffer.from(await response.arrayBuffer()),asWav(audio));
  assert.equal((await post('chat/completions',resume)).status,409);
  assert.equal((await post('chat/completions',body)).status,410);
});
test('reject browser origins and calls without the launch token',async t=>{
  const post=await fixture(t,()=>assert.fail());
  assert.equal((await post('chat/completions',{}, {origin:'https://example.org'})).status,403);
  assert.equal((await post('chat/completions',{}, {authorization:''})).status,401);
});
