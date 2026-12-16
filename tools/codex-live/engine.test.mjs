// Opt-in check against the built game CLI. Only uses a disposable profile.
import test from 'node:test';
import assert from 'node:assert/strict';
import {randomBytes} from 'node:crypto';
import {once} from 'node:events';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {mkdtemp,writeFile,rm} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {makeServer} from './server.mjs';

test('game CLI exposes a real per-turn avatar queue and commits a reaction', {skip:!process.env.OA_TEST_CLI},async t=>{
  const dir=await mkdtemp(join(tmpdir(),'oa-live-test-'));
  t.after(()=>rm(dir,{recursive:true,force:true}));
  const token=randomBytes(32).toString('hex');
  let committed=false;
  const server=makeServer({token,converse:async({tools,onTool})=>{
    assert.deepEqual(tools.map(t=>t.name),['avatar_state','avatar_apply']);
    const state=JSON.parse(await onTool('avatar_state',{}));
    assert.ok(!state.error);
    const result=JSON.parse(await onTool('avatar_apply',{request_id:'smoke1',action:'reaction',value:'angry'}));
    assert.ok(!result.error,result.error);
    committed=true;
    return {text:'Готово.'};
  }});
  server.listen(17843,'127.0.0.1');
  await once(server,'listening');
  t.after(()=>server.close());
  const file=join(dir,'profile.json');
  await writeFile(file,JSON.stringify({harness:'http',endpoint:'http://127.0.0.1:17843/v1/chat/completions',
    model:'codex-live',speech:{speak_replies:false}}));
  const result=await promisify(execFile)(resolve(process.env.OA_TEST_CLI),['probe-turn',file,'--text','Проверка соединения.'],
    {env:{...process.env,OPENANIMATES_LIVE_TOKEN:token},windowsHide:true,timeout:25000});
  assert.equal(JSON.parse(result.stdout).history_messages,2);
  assert.equal(committed,true);
});
