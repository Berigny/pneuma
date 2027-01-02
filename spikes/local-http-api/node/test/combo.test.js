// Tests for the combo provider, its store and its wiring into the chat
// server. All providers are scripted loopback servers or local fakes.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { once } from 'node:events';

import { assertPrivate } from './privateFile.js';
import { parseSteps } from '../combo-connect.mjs';
import { readCombos, saveCombo } from '../src/comboStore.js';
import { ComboProvider, validateComboSteps } from '../src/providers/combo.js';
import { GatewayProvider } from '../src/providers/gateway.js';
import { OpenAiApiProvider } from '../src/providers/openaiApi.js';
import { OllamaProvider } from '../src/providers/ollama.js';
import { MockProvider } from '../src/providers/mock.js';
import { PiiVault } from '../src/pii.js';
import { createServer } from '../src/server.js';

// A scripted OpenAI-compatible endpoint. `routes` maps model ids to a
// status and body; the default is a 200 with a canned reply for that model.
async function fakeEndpoint(t, routes = {}, id = 'endpoint') {
  const calls = [];
  const server = http.createServer(async (req, res) => {
    if (req.method === 'POST' && req.url === '/v1/chat/completions') {
      let body = '';
      for await (const chunk of req) body += chunk;
      const parsed = JSON.parse(body);
      calls.push(parsed);
      const route = routes[parsed.model] ?? { status: 200 };
      if (route.status === 200) {
        res.writeHead(200, { 'content-type': 'application/json' });
        res.end(route.raw ?? JSON.stringify({
          model: parsed.model,
          choices: [{ message: { role: 'assistant', content: route.text ?? `reply from ${parsed.model}` } }],
        }));
        return;
      }
      res.writeHead(route.status, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ error: 'scripted refusal' }));
      return;
    }
    res.writeHead(404).end();
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const baseUrl = `http://127.0.0.1:${server.address().port}/v1`;
  return { baseUrl, calls, server, provider: new OpenAiApiProvider({ id, label: 'Endpoint', baseUrl, model: 'unused' }) };
}

function resolverFor(...providers) {
  const map = new Map(providers.map(p => [p.id, p]));
  return id => map.get(id);
}

test('combo steps name one to eight explicit provider/model pairs', () => {
  assert.throws(() => validateComboSteps([]), /one to eight/);
  assert.throws(() => validateComboSteps(new Array(9).fill({ providerId: 'a', modelId: 'b' })), /one to eight/);
  assert.throws(() => validateComboSteps([{ providerId: 'a', modelId: 'auto' }]), /explicit model/);
  assert.throws(() => validateComboSteps([{ providerId: '', modelId: 'b' }]), /provider id/);
  assert.throws(() => validateComboSteps([{ providerId: 'a', modelId: 'b', options: ['not', 'plain'] }]), /plain object/);
  const steps = validateComboSteps([{ providerId: 'suite', modelId: 'tier-low', options: { effort: 'low' } }]);
  assert.equal(Object.isFrozen(steps), true);
  assert.deepEqual(steps[0], { providerId: 'suite', modelId: 'tier-low', options: { effort: 'low' } });
});

test('a combo fails over across providers on an explicit rejection', async (t) => {
  const a = await fakeEndpoint(t, { 'm-one': { status: 429 } }, 'pool-a');
  const b = await fakeEndpoint(t, { 'm-two': { status: 200, text: 'second provider answered' } }, 'pool-b');
  const combo = new ComboProvider({
    id: 'combo', label: 'Pool', resolve: resolverFor(a.provider, b.provider),
    steps: [{ providerId: 'pool-a', modelId: 'm-one' }, { providerId: 'pool-b', modelId: 'm-two' }],
  });

  const result = await combo.complete('s1', { userPrompt: 'Scripted prompt.' });
  assert.equal(result.text, 'second provider answered');
  assert.equal(result.providerId, 'combo');
  assert.deepEqual(result.comboAttempts.map(x => x.outcome), ['refused-429', 'answered']);
  assert.equal(a.calls.length, 1);
  assert.equal(b.calls.length, 1);
  assert.equal(b.calls[0].model, 'm-two');
});

test('steps can switch tiers and levels inside one provider suite', async (t) => {
  const suite = await fakeEndpoint(t, {
    'tier-low': { status: 429 },
    'tier-mid': { status: 200, text: 'mid tier answered' },
    'tier-high': { status: 200, text: 'high tier answered' },
  });
  const combo = new ComboProvider({
    id: 'suite-combo', label: 'Suite', resolve: resolverFor(suite.provider),
    steps: [
      { providerId: 'endpoint', modelId: 'tier-low' },
      { providerId: 'endpoint', modelId: 'tier-mid', options: { effort: 'high' } },
      { providerId: 'endpoint', modelId: 'tier-high' },
    ],
  });

  const result = await combo.complete('s1', { userPrompt: 'Scripted prompt.' });
  assert.equal(result.text, 'mid tier answered');
  assert.deepEqual(suite.calls.map(c => c.model), ['tier-low', 'tier-mid']);
  assert.equal(suite.calls[1].effort, 'high', 'step options reach the request body');
  assert.equal(suite.calls[1].stream, false, 'options cannot override adapter fields');
});

test('step options never override the adapter essentials', async (t) => {
  const suite = await fakeEndpoint(t, { 'tier-low': { status: 200 } });
  const combo = new ComboProvider({
    id: 'suite-combo', label: 'Suite', resolve: resolverFor(suite.provider),
    steps: [{ providerId: 'endpoint', modelId: 'tier-low', options: { model: 'forged', stream: true } }],
  });
  const result = await combo.complete('s1', { userPrompt: 'Scripted prompt.' });
  assert.equal(result.text, 'reply from tier-low');
  assert.equal(suite.calls[0].model, 'tier-low');
  assert.equal(suite.calls[0].stream, false);
});

test('a garbled answer stops the combo: delivery is uncertain, never replayed', async (t) => {
  const a = await fakeEndpoint(t, { 'm-one': { status: 200, raw: 'this is not json' } }, 'pool-a');
  const b = await fakeEndpoint(t, { 'm-two': { status: 200 } }, 'pool-b');
  const combo = new ComboProvider({
    id: 'combo', label: 'Pool', resolve: resolverFor(a.provider, b.provider),
    steps: [{ providerId: 'pool-a', modelId: 'm-one' }, { providerId: 'pool-b', modelId: 'm-two' }],
  });

  await assert.rejects(() => combo.complete('s1', { userPrompt: 'Scripted prompt.' }), /uncertain/);
  assert.equal(b.calls.length, 0, 'no replay to the next step after an uncertain submission');

  const next = await combo.complete('s2', { userPrompt: 'A later turn.' });
  assert.deepEqual(next.comboAttempts.map(x => x.outcome), ['cooldown', 'answered']);
  assert.equal(a.calls.length, 1, 'the uncertain deployment is avoided on the next turn');
});

test('a missing suite tier is an explicit refusal and fails over', async (t) => {
  const suite = await fakeEndpoint(t, {
    'tier-low': { status: 404 },
    'tier-high': { status: 200, text: 'high tier answered' },
  }, 'suite');
  const ollamaStyle = new OllamaProvider({ id: 'suite', baseUrl: suite.baseUrl.replace(/\/v1$/, ''), model: 'unused' });
  const combo = new ComboProvider({
    id: 'combo', label: 'Suite', resolve: resolverFor(ollamaStyle),
    steps: [{ providerId: 'suite', modelId: 'tier-low' }, { providerId: 'suite', modelId: 'tier-high' }],
  });

  const result = await combo.complete('s1', { userPrompt: 'Scripted prompt.' });
  assert.equal(result.text, 'high tier answered');
  assert.deepEqual(result.comboAttempts.map(x => x.outcome), ['refused-404', 'answered']);
});

test('an unreachable step fails over; an exhausted combo names its attempts', async (t) => {
  const dead = await fakeEndpoint(t, { 'm-one': { status: 200 } }, 'pool-a');
  const deadPort = dead.server.address().port;
  dead.server.close();
  await once(dead.server, 'close');

  const b = await fakeEndpoint(t, { 'm-two': { status: 200, text: 'backup answered' } }, 'pool-b');
  const combo = new ComboProvider({
    id: 'combo', label: 'Pool', resolve: resolverFor(dead.provider, b.provider),
    steps: [{ providerId: 'pool-a', modelId: 'm-one' }, { providerId: 'pool-b', modelId: 'm-two' }],
  });
  assert.equal(new URL(dead.provider.baseUrl).port, String(deadPort));

  const result = await combo.complete('s1', { userPrompt: 'Scripted prompt.' });
  assert.equal(result.text, 'backup answered');
  assert.equal(result.comboAttempts[0].outcome, 'unreachable');

  const failing = await fakeEndpoint(t, { 'm-one': { status: 403 } }, 'only');
  const empty = new ComboProvider({
    id: 'combo2', label: 'Empty', resolve: resolverFor(failing.provider),
    steps: [{ providerId: 'only', modelId: 'm-one' }, { providerId: 'missing', modelId: 'm-two' }],
  });
  await assert.rejects(
    () => empty.complete('s1', { userPrompt: 'Scripted prompt.' }),
    (err) => err.code === 'combo-exhausted'
      && err.comboAttempts[0].outcome === 'refused-403'
      && err.comboAttempts[1].outcome === 'unavailable',
  );
});

test('a combo is local only while every step resolves to a local worker', async (t) => {
  const mock = new MockProvider({ id: 'mock' });
  const localApi = new OpenAiApiProvider({ id: 'ollama', label: 'Local', baseUrl: 'http://127.0.0.1:11434/v1', model: 'x' });
  const gateway = new GatewayProvider({ baseUrl: 'http://127.0.0.1:20128/v1' });
  const remote = new OpenAiApiProvider({ id: 'remote', label: 'Remote', baseUrl: 'https://api.example.com/v1', model: 'x' });
  const steps = ids => ids.map(id => ({ providerId: id, modelId: 'm' }));

  assert.equal(new ComboProvider({ id: 'c', steps: steps(['mock', 'ollama']), resolve: resolverFor(mock, localApi) }).local, true);
  assert.equal(new ComboProvider({ id: 'c', steps: steps(['mock', 'local-gateway']), resolve: resolverFor(mock, gateway) }).local, false);
  assert.equal(new ComboProvider({ id: 'c', steps: steps(['mock', 'remote']), resolve: resolverFor(mock, remote) }).local, false);
  assert.equal(new ComboProvider({ id: 'c', steps: steps(['mock', 'missing']), resolve: resolverFor(mock) }).local, false);
});

test('combo definitions persist outside the repository and survive a reload', (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-combo-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const file = path.join(dir, 'combos.json');

  const saved = saveCombo({ label: 'Free auto', steps: parseSteps(['local-gateway:free-auto', 'ollama:tier-low']) }, file);
  assert.equal(saved.id, 'free-auto');
  assert.equal(saved.steps.length, 2);
  assertPrivate(file);

  const again = saveCombo({ label: 'Free auto', steps: parseSteps(['ollama:tier-high']) }, file);
  assert.equal(again.id, 'free-auto-2', 'a repeated label earns a fresh id');

  const loaded = readCombos(file);
  assert.equal(loaded.length, 2);
  assert.deepEqual(loaded[0].steps[0], { providerId: 'local-gateway', modelId: 'free-auto' });

  fs.writeFileSync(file, JSON.stringify([...loaded, { id: '', label: 'broken' }, { id: 'x', label: 'bad', steps: [] }]));
  assert.equal(readCombos(file).length, 2, 'malformed entries supply no combo');
  assert.throws(() => parseSteps(['no-colon']), /provider:model/);
  assert.deepEqual(parseSteps(['suite:tier:low'])[0], { providerId: 'suite', modelId: 'tier:low' });
});

test('the chat server lists combos and chats through them with redacted steps', async (t) => {
  const gateway = await fakeEndpoint(t, { 'free-auto': { status: 200, text: 'combo reply' } });
  const gatewayProvider = new GatewayProvider({ baseUrl: gateway.baseUrl });
  const server = createServer({
    providers: [gatewayProvider],
    piiVault: new PiiVault({ dir: null }),
    combos: [{ id: 'free-auto-pool', label: 'Free auto', steps: [{ providerId: 'local-gateway', modelId: 'free-auto' }] }],
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const inventory = await (await fetch(base + '/api/providers')).json();
  assert.ok(inventory.some(p => p.id === 'free-auto-pool' && p.kind === 'combo'));

  const reply = await (await fetch(base + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ prompt: 'Reach me at ada@example.com about the trial.', model: 'free-auto-pool', session_id: 'combo-trial' }),
  })).json();
  assert.equal(reply.reply, 'combo reply');
  assert.equal(reply.provider, 'free-auto-pool');
  assert.equal(gateway.calls.length, 1);
  const sent = JSON.stringify(gateway.calls[0]);
  assert.ok(!sent.includes('ada@example.com'), 'a remote-marked gateway step is pseudonymised');
});

test('empty answers, timeouts and server failures never send to a second tier', async () => {
  for (const status of [null, 408, 500, 503]) {
    const calls = [];
    const combo = new ComboProvider({ id: 'fixture', resolve: () => ({
      complete: async (_, input) => {
        calls.push(input.modelName);
        if (status) throw Object.assign(new Error(), { status });
        return { text: ' ' };
      },
    }), steps: ['a', 'b'].map(modelId => ({ providerId: 'suite', modelId })) });
    await assert.rejects(combo.complete('s', {}), { code: 'delivery-uncertain' });
    assert.deepEqual(calls, ['a']);
  }
});

test('a changed fallback cannot receive a previously local selection', async () => {
  let sent = false;
  const replacement = { local: false, complete() { sent = true; } };
  let next = { kind: 'mock', complete() { throw Error(); } };
  const first = { kind: 'mock', async complete() {
    next = replacement;
    throw Object.assign(Error(), { status: 429 });
  } };
  const combo = new ComboProvider({ id: 'test', steps: [
    { providerId: 'first', modelId: 'one' }, { providerId: 'second', modelId: 'two' },
  ], resolve: id => id === 'first' ? first : next });
  assert.equal(combo.local, true);
  await assert.rejects(combo.complete('s', { userPrompt: 'Continue.', priorSummary: ['Synthetic'] }),
    { code: 'release-denied' });
  assert.equal(sent, false);
});

test('a stale conversation stops a local fallback before it receives the selection', async () => {
  const calls = [];
  let current = true;
  const combo = new ComboProvider({ id: 'test', steps: [
    { providerId: 'first', modelId: 'one' }, { providerId: 'second', modelId: 'two' },
  ], resolve: id => ({ kind: 'mock', async complete() {
    calls.push(id);
    current = false;
    throw Object.assign(Error(), { status: 429 });
  } }) });
  await assert.rejects(combo.complete('s', { userPrompt: 'Test', priorSummary: ['Private'] },
    async () => { if (!current) throw Error('Position changed'); }), /Position changed/);
  assert.deepEqual(calls, ['first']);
});
