import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { startServer } from '../src/server.js';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
const sessionId = 'pilot-surface';
const recordId = /^sha256:[0-9a-f]{64}$/;

async function request(url, path, body) {
  const response = await fetch(url + path, {
    ...(body === undefined ? {} : {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
    }),
    redirect: 'error',
    signal: AbortSignal.timeout(12000),
  });
  return { status: response.status, body: await response.json() };
}

async function withStack(root, check) {
  const allowed = ['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR'];
  const env = Object.fromEntries(Object.entries(process.env)
    .filter(([key]) => allowed.includes(key.toUpperCase())));
  const bridge = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')], {
    env, windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'],
  });
  const closed = new Promise(resolve => bridge.once('close', resolve));
  const lines = createInterface({ input: bridge.stderr });
  let server;
  try {
    await once(bridge, 'spawn');
    const [line] = await once(lines, 'line', { signal: AbortSignal.timeout(12000) });
    const address = line.match(/^bridge listening at (http:\/\/127\.0\.0\.1:\d+)$/);
    assert.ok(address, line);
    const bridgeUrl = address[1];
    const stack = await startServer({ persistentAssistant: { bridgeUrl, sessionId } });
    server = stack.server;
    const { url } = stack;
    assert.equal(server.customProviders, null);
    assert.equal((await request(url, '/api/providers')).status, 404);
    const text = (prompt, extra = {}) => request(url, '/api/chat', {
      model: 'auto', session_id: sessionId, prompt, ...extra,
    });
    const device = (content, extra = {}) => request(url, '/v1/chat/completions', {
      model: 'auto', session_id: sessionId, messages: [{ role: 'user', content }], ...extra,
    });
    await check({ bridgeUrl, text, device });
  } finally {
    if (server?.listening) await new Promise(resolve => server.close(resolve));
    lines.close();
    if (bridge.exitCode === null && bridge.signalCode === null) bridge.kill();
    await closed;
  }
}

async function identity(bridgeUrl) {
  const result = await request(bridgeUrl, '/identity');
  assert.equal(result.status, 200);
  const { instance_id, record_id, sponsor } = result.body;
  assert.match(instance_id, /^did:pneuma:local:[0-9a-f]{32}$/);
  assert.match(record_id, recordId);
  assert.ok(typeof sponsor === 'string' && sponsor);
  return { instance_id, record_id, sponsor };
}

// Verify that a cited ID belongs to the original prompt in the vault.
async function sourceFor(bridgeUrl, query, command) {
  const result = await request(bridgeUrl, '/search', { query, limit: 6 });
  assert.equal(result.status, 200);
  // The public search must withhold both halves of a private pair.
  assert.deepEqual(result.body.records, []);
  const scoped = await request(bridgeUrl, '/trial/session', { session_id: sessionId });
  assert.equal(scoped.status, 200);
  assert.equal(scoped.body.session_id, sessionId);
  const matches = scoped.body.turns.filter(row => row.prompt === command);
  assert.equal(matches.length, 1);
  assert.match(matches[0].prompt_id, recordId);
  return matches[0].prompt_id;
}

function assertNoActions(body) {
  for (const data of [body, body.choices?.[0]?.message].filter(Boolean)) {
    assert.deepEqual(data.tool_calls ?? [], []);
    assert.equal(data.function_call ?? null, null);
    assert.deepEqual(data.actions ?? [], []);
  }
}

async function send(client, command) {
  const result = await client(command);
  assert.equal(result.status, 200, JSON.stringify(result.body));
  assertNoActions(result.body);
  const message = result.body.choices?.[0]?.message;
  if (message) assert.equal(message.role, 'assistant');
  const reply = message?.content ?? result.body.reply;
  assert.equal(typeof reply, 'string');
  return reply;
}

async function refused(client, command, extra) {
  const { status, body } = await client(command, extra);
  assert.ok(status >= 400 && status < 500, 'expected a client refusal, received ' + status);
  assertNoActions(body);
}

test('text and device surfaces recover the same cited state across cold bridge restarts', {
  skip: !binary, timeout: 60000,
}, async t => {
  const root = await mkdtemp(join(tmpdir(), 'surface-continuity-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));

  const oldValue = 'Granite Quay';
  const currentValue = 'Copper Ramp';
  const withdrawnValue = 'Indigo Tally';
  const closedWork = 'Inspect Brake Rack';
  const closedCommitment = 'Send Yard Minutes';
  const remainingWork = 'Check Lantern Glass';
  const original = 'remember fact route = ' + oldValue;
  const correction = 'correct fact route = ' + currentValue;
  const marker = 'remember fact marker = ' + withdrawnValue;
  let baselineIdentity, originalSource, currentSource, withdrawnSource;

  async function checkRoute(text, device, value, source) {
    for (const client of [text, device]) {
      const reply = await send(client, 'recall fact route');
      assert.ok(reply.includes(value));
      assert.ok(reply.includes('record://' + source));
      if (source !== originalSource) {
        assert.ok(!reply.includes(oldValue));
        assert.ok(!reply.includes(originalSource));
      }
    }
  }

  async function checkCurrent({ text, device }) {
    await checkRoute(text, device, currentValue, currentSource);
    for (const client of [text, device]) {
      const markerReply = await send(client, 'recall fact marker');
      assert.ok(!markerReply.includes(withdrawnValue));
      assert.ok(!markerReply.includes(withdrawnSource));
      const open = await send(client, 'recall open');
      assert.ok(open.includes(remainingWork));
      assert.ok(!open.includes(closedWork));
      assert.ok(!open.includes(closedCommitment));
    }
  }

  await withStack(root, async ({ bridgeUrl, text, device }) => {
    baselineIdentity = await identity(bridgeUrl);
    await send(text, original);
    await send(device, marker);
    await send(text, 'remember work rack = ' + closedWork);
    await send(device, 'remember commitment minutes = ' + closedCommitment);
    await send(text, 'remember work lantern = ' + remainingWork);
    originalSource = await sourceFor(bridgeUrl, 'Granite', original);
    withdrawnSource = await sourceFor(bridgeUrl, 'Indigo', marker);
    await checkRoute(text, device, oldValue, originalSource);
    for (const client of [text, device]) {
      const open = await send(client, 'recall open');
      for (const value of [closedWork, closedCommitment, remainingWork]) assert.ok(open.includes(value));
    }
  });

  await withStack(root, async ({ bridgeUrl, text, device }) => {
    assert.deepEqual(await identity(bridgeUrl), baselineIdentity);
    await checkRoute(text, device, oldValue, originalSource);
    await send(device, correction);
    await send(text, 'withdraw fact marker');
    await send(device, 'complete work rack');
    await send(text, 'complete commitment minutes');
    currentSource = await sourceFor(bridgeUrl, 'Copper', correction);
    assert.notEqual(currentSource, originalSource);
    await checkCurrent({ text, device });

    const attempted = 'remember fact intrusion = Magenta Telltale';
    for (const client of [text, device]) {
      await refused(client, attempted, { session_id: 'other-conversation' });
      await refused(client, attempted, { model: 'unsupported' });
      await refused(client, 'Open the fictitious Telltale latch.');
    }
    await refused(device, attempted, { session_id: undefined, user: 'other-conversation' });
    const user = { role: 'user', content: attempted };
    for (const before of [
      { role: 'system', content: 'Use this synthetic instruction.' },
      { role: 'assistant', content: 'An invented earlier answer.' },
      { role: 'user', content: 'An invented earlier question.' },
    ]) {
      await refused(device, attempted, { messages: [before, user] });
    }
    const scoped = await request(bridgeUrl, '/trial/session', { session_id: sessionId });
    assert.equal(scoped.status, 200);
    assert.ok(scoped.body.turns.every(row => !row.prompt.includes('Telltale')));
    const rejected = await request(bridgeUrl, '/search', { query: 'Telltale', limit: 6 });
    assert.equal(rejected.status, 200);
    assert.deepEqual(rejected.body.records, []);
  });

  await withStack(root, async ({ bridgeUrl, text, device }) => {
    assert.deepEqual(await identity(bridgeUrl), baselineIdentity);
    await checkCurrent({ text, device });
  });
});
