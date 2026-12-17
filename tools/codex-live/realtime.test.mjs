import test from 'node:test';
import assert from 'node:assert/strict';
import { conversation } from './realtime.mjs';

const tools = [
  {
    type: 'function',
    name: 'thank',
    description: 'Express gratitude',
    inputSchema: { type: 'object', properties: {} },
  },
];
function rpc({ account = 'chatgpt', onTurn, sent = [], notify = () => {} } = {}) {
  return (signal, receive) => {
    const client = {
      send: (msg) => sent.push(msg),
      async call(method, p) {
        if (method === 'account/read') return { account: { type: account } };
        if (method === 'thread/start') {
          assert.equal(p.ephemeral, true);
          assert.equal(p.sandbox, 'read-only');
          assert.equal(p.approvalPolicy, 'on-request');
          return { thread: { id: 'local' } };
        }
        if (method === 'turn/start') {
          await onTurn(receive, p);
          receive({
            method: 'item/completed',
            params: { threadId: 'local', item: { type: 'agentMessage', text: 'Спасибо!' } },
          });
          receive({ method: 'turn/completed', params: { threadId: 'local', turn: { status: 'completed' } } });
        }
        if (method === 'thread/realtime/start') {
          assert.equal(p.transport.type, 'webrtc');
          assert.equal(p.includeStartupContext, false);
          assert.equal(p.clientManagedHandoffs, true);
          notify();
        }
      },
      close: () => {},
    };
    return client;
  };
}

test('dispatch only declared tools on this thread, reject approvals and duplicate calls', async () => {
  const sent = [],
    calls = [];
  const onTurn = async (receive) => {
    const params = { tool: 'thank', threadId: 'local', arguments: {}, callId: 'once' };
    for (const [i, change] of [
      {},
      {},
      { threadId: 'other', callId: 'two' },
      { tool: 'unknown', callId: 'three' },
    ].entries())
      receive({ id: i, method: 'item/tool/call', params: { ...params, ...change } });
    receive({ id: 9, method: 'item/commandExecution/requestApproval', params: {} });
  };
  const out = await conversation(
    {
      text: 'hello',
      tools,
      onTool: async (name) => {
        calls.push(name);
        return 'OK';
      },
    },
    rpc({ sent, onTurn }),
  );
  assert.deepEqual(calls, ['thank']);
  assert.equal(out.text, 'Спасибо!');
  assert.equal(sent.filter((m) => m.error).length, 4);
  assert.equal(sent.find((m) => m.id === 0).result.contentItems[0].text, 'OK');
});

test('reject invalid PCM and API-key fallback', async () => {
  await assert.rejects(conversation({ pcm: Buffer.alloc(7) }, rpc()), /PCM16/);
  await assert.rejects(conversation({ text: 'test' }, rpc({ account: 'apiKey' })), /login/);
  await assert.rejects(conversation({ text: 'test', signal: AbortSignal.abort() }, rpc()), {
    name: 'AbortError',
  });
});

test('a delegated utterance waits for a matching final transcript and returns mono speech', async () => {
  let closed = false,
    turns = 0;
  const pcm = Buffer.alloc(960);
  const onTurn = async (_, p) => {
    turns++;
    assert.equal(p.input[0].text, 'Поблагодари');
  };
  const media = async (_, receive) => {
    setImmediate(() => {
      receive({ offer: 'sdp' });
      receive({ ready: true });
    });
    return {
      send(event) {
        if (event.pcm) {
          assert.equal(event.pcm, pcm.toString('base64'));
          receive({ role: 'assistant', text: 'Checking…' });
          receive({ delegation: 'call', user: 'user1' });
          receive({ turn: 'user1', role: 'user', text: 'Поблагодари' });
        } else {
          assert.equal(event.delegation, 'call');
          assert.equal(event.speak, 'Спасибо!');
          receive({ role: 'assistant', text: event.speak });
          receive({ pcm: Buffer.alloc(960, 10).toString('base64') });
          for (let i = 0; i < 64; i++) receive({ pcm: pcm.toString('base64') });
        }
      },
      close() {
        closed = true;
      },
    };
  };
  const out = await conversation({ pcm, tools }, rpc({ onTurn }), media);
  assert.equal(turns, 1);
  assert.ok(closed);
  assert.equal(out.text, 'Спасибо!');
  assert.equal(out.transcript, 'Поблагодари');
  assert.equal(out.pcm.length, 5760);
});

test('speech-only mode never invokes tools or sends input audio', async () => {
  const media = async (_, receive) => {
    setImmediate(() => {
      receive({ offer: 'sdp' });
      receive({ ready: true });
    });
    return {
      send(event) {
        assert.equal(event.speak, 'Hello');
        receive({ role: 'assistant', text: 'Hello' });
        receive({ pcm: Buffer.alloc(960, 10).toString('base64') });
        for (let i = 0; i < 64; i++) receive({ pcm: Buffer.alloc(960).toString('base64') });
      },
      close() {},
    };
  };
  const out = await conversation({ speech: 'Hello' }, rpc(), media);
  assert.equal(out.text, 'Hello');
  assert.equal(out.transcript, '');
  assert.ok(out.pcm.length > 0);
});
