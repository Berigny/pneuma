// Loopback tests for the shared chat entry and saved candidate nominations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { once } from 'node:events';
import fs from 'node:fs';
import { createServer as createHttpServer } from 'node:http';
import os from 'node:os';
import path from 'node:path';

import { CustomProviderStore } from '../src/customProviders.js';
import { defaultPreferences, InferencePolicy } from '../src/inferencePolicy.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { MockProvider } from '../src/providers/mock.js';
import { OpenAiApiProvider } from '../src/providers/openaiApi.js';

const endpoints = ['/api/chat', '/v1/chat/completions'];
const digest = value => createHash('sha256').update(value).digest('hex');

function settings(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-auto-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const preferences = path.join(dir, 'preferences.json');
  for (const [key, value] of [['PNEUMA_PREFERENCES_FILE', preferences], ['PNEUMA_ROUTING_FILE', ':memory:']]) {
    const previous = process.env[key];
    process.env[key] = value;
    t.after(() => {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    });
  }
  fs.writeFileSync(preferences, JSON.stringify({ manual: ['candidate'] }));
  return new CustomProviderStore({ file: path.join(dir, 'providers.json') });
}

async function listen(t, server) {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => new Promise(resolve => server.close(resolve)));
  return 'http://127.0.0.1:' + server.address().port;
}

async function chat(base, endpoint, model, extra = {}) {
  const message = endpoint === '/api/chat' ? { prompt: 'Synthetic question.' }
    : { messages: [{ role: 'user', content: 'Synthetic question.' }] };
  const response = await fetch(base + endpoint, {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'synthetic-session', model, ...message, ...extra }),
  });
  return { status: response.status, body: await response.json() };
}

test('both endpoints refuse auto without verified routing even with a credential and preferences', async t => {
  const { createServer } = await import('../src/server.js');
  const customProviderStore = settings(t);
  const calls = [];
  const recorded = [];
  let readContext = 0;
  const manual = new OpenAiApiProvider({ id: 'manual', model: 'chosen-model', apiKey: 'fixture-key' });
  manual.complete = async () => { calls.push('manual'); return { text: 'Explicit reply.' }; };
  const mock = new MockProvider();
  mock.complete = async () => { calls.push('mock'); return { text: 'Offline reply.' }; };
  const base = await listen(t, createServer({
    providers: [mock, manual], customProviderStore, piiProtection: false,
    leaderboard: { recordTurn() {} },
    captureClient: { recordTurn: async event => { recorded.push(event); } },
    recallClient: { recall: async () => { readContext++; return { records: [] }; } },
  }));
  const saved = await fetch(base + '/api/inference', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ ...defaultPreferences, automatic: true }),
  });
  assert.equal(saved.status, 200);
  assert.equal((await saved.json()).ready, false);

  for (const endpoint of endpoints) {
    const refused = await chat(base, endpoint, 'auto');
    assert.equal(refused.status, 503);
    assert.match(refused.body.error, /No verified automatic route/);
    assert.equal((await chat(base, endpoint, 'auto', { model_id: 'candidate' })).status, 400);
    assert.equal((await chat(base, endpoint, 'missing')).status, 404);
    assert.equal((await chat(base, endpoint, '')).status, 400);
  }
  assert.deepEqual(calls, []);
  assert.deepEqual(recorded, []);
  assert.equal(readContext, 0);
  for (const endpoint of endpoints) {
    const result = await chat(base, endpoint, 'manual');
    assert.equal(result.status, 200);
    assert.equal(result.body.reply ?? result.body.choices[0].message.content, 'Explicit reply.');
  }
  assert.deepEqual(calls, ['manual', 'manual']);
  assert.deepEqual(recorded.map(event => event.model), ['manual', 'manual']);
});

function admittedWorkers() {
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const sponsor = 'ed25519:' + publicKey.export({ format: 'jwk' }).x;
  const instanceId = 'did:pneuma:local:' + '1'.repeat(32);
  const identity = { record_id: 'identity-fixture', instance_id: instanceId, sponsor };
  const records = new Map();
  const sent = [];
  const metadata = id => ({
    revision: digest(id), capabilities: ['text'], latency: { timeoutMs: 1000 },
    cost: { currency: 'USD', inputMicrosPerMillionTokens: 0, outputMicrosPerMillionTokens: 0 },
  });
  const adapters = ['first', 'second'].map(id => {
    const adapter = new MockProvider({ id });
    const modelId = id + '-model';
    adapter.descriptor = { ...metadata(id), models: [{ id: modelId, ...metadata(modelId) }] };
    adapter.complete = async (_session, state) => {
      sent.push({ id, prompt: state.userPrompt });
      if (id === 'first') throw new Error('Synthetic upstream diagnostic');
      return { text: 'Second worker reply.', model: modelId };
    };
    const fields = {
      instanceId, sponsorId: sponsor, providerId: id, modelId,
      descriptorDigest: providerDescriptorDigest(adapter.describe(), modelId),
      baselineId: 'test-baseline', baselineDigest: digest(modelId), passedAt: '2026-12-31T00:00:00Z',
    };
    records.set(id, { ...fields, signature: sign(null, providerAdmissionBytes(fields), privateKey).toString('base64url') });
    return adapter;
  });
  const registry = new ProviderRegistry({
    instanceId, sponsor: { id: sponsor, publicKey }, providers: adapters,
    trustedLocalAdapters: adapters, readAdmission: async ({ providerId }) => records.get(providerId),
    verifyBaseline: async admission => admission.baselineDigest === digest(admission.modelId),
  });
  return { registry, identity, sent };
}

test('both endpoints leave uncertain delivery on the selected worker without replay', async t => {
  const { createServer } = await import('../src/server.js');
  const bridgeUrl = await listen(t, createHttpServer((req, res) => {
    req.resume();
    req.on('end', () => {
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ eligible: true, reserve: 0 }));
    });
  }));
  for (const endpoint of endpoints) {
    await t.test(endpoint, async trial => {
      const { registry, identity, sent } = admittedWorkers();
      const policy = new InferencePolicy({ file: ':memory:' });
      trial.after(() => policy.close());
      policy.save({ ...defaultPreferences, automatic: true });
      const validUntil = Date.now() + 60000;
      const base = await listen(trial, createServer({
        providerRegistry: registry, identityClient: { get: async () => identity },
        piiVault: { forRequest: () => ({ tokenize: text => ({ text, counts: {} }) }) },
        autoRouting: { policy, bridgeUrl, assess: async target => ({
          ...target, passed: true, context: 4096, validUntil,
          correct: target.providerId === 'first' ? 10 : 9, cases: 10,
          correctSilence: 1, silenceCases: 1, latencyMs: 100, meanGrade: 190,
        }) },
      }));
      const result = await chat(base, endpoint, 'auto');
      assert.equal(result.status, 503);
      assert.equal(result.body.code, 'delivery-uncertain');
      assert.doesNotMatch(result.body.error, /upstream diagnostic/);
      assert.deepEqual(sent, [{ id: 'first', prompt: 'Synthetic question.' }]);
      assert.equal(policy.summary().history[0].failures, 1);
    });
  }
});
