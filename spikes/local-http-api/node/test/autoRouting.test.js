import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { checker } from './routingBridge.js';
import { once } from 'node:events';
import { createServer as http } from 'node:http';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createServer } from '../src/server.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { AutoRouter } from '../src/autoRouting.js';
import { InferencePolicy, defaultPreferences } from '../src/inferencePolicy.js';
import { MockProvider } from '../src/providers/mock.js';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
const sha = s => createHash('sha256').update(s).digest('hex');
const now = Date.parse('2026-12-30T12:00:00Z');
const preferences = { ...defaultPreferences, automatic: true, monthly: 1000000 };
const options = { skip: !binary, timeout: 30000 };
const rates = (i, o) => ({ currency: 'USD', inputMicrosPerMillionTokens: i, outputMicrosPerMillionTokens: o });
const metadata = (id, i, o) => ({ id, revision: sha(id), capabilities: ['text'],
  cost: rates(i, o), latency: { timeoutMs: 5000 } });
const assessed = target => ({ ...target, passed: true, context: 4096, validUntil: now + 60000,
  correct: 98, cases: 100, correctSilence: 10, silenceCases: 10, latencyMs: 1500, meanGrade: 190 });

async function listen(t, server) {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  return 'http://127.0.0.1:' + server.address().port;
}

function authority() {
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const identity = { record_id: 'current', instance_id: 'did:pneuma:local:' + '1'.repeat(32),
    sponsor: 'ed25519:' + publicKey.export({ format: 'jwk' }).x };
  const records = new Map();
  function admit(descriptor, modelId) {
    const fields = { instanceId: identity.instance_id, sponsorId: identity.sponsor,
      providerId: descriptor.id, modelId, descriptorDigest: providerDescriptorDigest(descriptor, modelId),
      baselineId: 'test-' + modelId, baselineDigest: sha('bench-' + modelId), passedAt: '2026-12-01T00:00:00Z' };
    records.set(modelId, { ...fields, signature: sign(null, providerAdmissionBytes(fields), privateKey).toString('base64url') });
  }
  return { identity, admit, records, trust: { instanceId: identity.instance_id,
    sponsor: { id: identity.sponsor, publicKey }, verifyBaseline: async () => true,
    readAdmission: async ({ modelId }) => records.get(modelId) } };
}

function setup(t) {
  const { trust, admit, records } = authority();
  const adapter = new MockProvider({ id: 'fixture' });
  adapter.descriptor = { revision: sha('provider'), capabilities: ['text'], cost: null,
    latency: { timeoutMs: 8000 }, models: [
      metadata('careful', 900000, 3000000), metadata('fast', 100000, 200000),
      metadata('pricey', 1000001, 100), metadata('unreviewed', 0, 0),
      { ...metadata('missing', 1, 1), cost: null },
    ] };
  for (const m of adapter.descriptor.models) if (m.id !== 'unreviewed') admit(adapter.describe(), m.id);
  const calls = [];
  adapter.complete = async (id, state) => { calls.push(state); return { text: 'OK', model: state.modelName }; };
  const registry = new ProviderRegistry({ ...trust, providers: [adapter] });
  const policy = new InferencePolicy({ file: ':memory:', now: () => now });
  t.after(() => policy.close());
  policy.save(preferences);
  const assess = async target => ({ ...assessed(target), latencyMs: target.modelId === 'fast' ? 90 : 4000,
    correct: (target.task === 'correction') === (target.modelId === 'careful') ? 99 : 91 });
  return { registry, policy, assess, calls, records };
}

test('task quality, locality, costs and budget filter candidates before ranking', options, async t => {
  const scope = setup(t);
  const router = new AutoRouter({ ...scope, bridgeUrl: await checker(t) });
  const names = async task => (await router.rank(task)).map(x => x.modelId);
  assert.deepEqual(await names('correction'), ['careful', 'fast']);
  assert.deepEqual(await names('chat'), ['fast', 'careful']);
  for (const mode of ['cost', 'speed']) {
    scope.policy.save({ ...preferences, mode });
    assert.deepEqual(await names('correction'), ['fast', 'careful']);
  }
  for (const setting of [{ monthly: 0 }, { maxOutput: 1 }, { automatic: false }, { privacy: 'local-only' }]) {
    scope.policy.save({ ...preferences, ...setting });
    assert.deepEqual(await names('chat'), []);
  }
  scope.policy.save(preferences);
  assert.deepEqual(await router.rank('chat', { bytes: 4096 }), []);
  assert.deepEqual(await names('arbitrary'), []);
  for (const override of [{ correctSilence: 9 }, { validUntil: now }, { task: 'reasoning' },
    { passed: false }, { descriptorDigest: 'other' }, { cases: 0 }]) {
    router.assess = async target => ({ ...assessed(target), meanGrade: 336, ...override });
    assert.deepEqual(await names('chat'), []);
  }
  assert.deepEqual(scope.calls, []);
});

test('revocation, expired results or changed spending preferences stop dispatch', options, async t => {
  const scope = setup(t);
  const router = new AutoRouter({ ...scope, bridgeUrl: await checker(t) });
  const [route] = await router.rank('chat');
  const send = () => router.complete(route, { userPrompt: 'a task' }, async () => {});
  scope.policy.save({ ...preferences, monthly: 0 });
  await assert.rejects(send);
  scope.policy.save(preferences);
  scope.records.delete(route.modelId);
  await assert.rejects(send);
  assert.deepEqual(scope.calls, []);
  assert.equal(scope.policy.used(), 0);
});

test('a connected library adds no manual worker, then a signed evaluation enables auto chat', options, async t => {
  const dir = await mkdtemp(join(tmpdir(), 'library-'));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const store = new CustomProviderStore({ file: join(dir, 'providers.json') });
  const calls = [];
  let catalog = [{ id: 'v1', context_length: 4096, pricing: { prompt: '0.0000001', completion: '0.0000002' } },
    { id: 'no-price' }];
  const base = await listen(t, http(async (req, res) => {
    if (req.url === '/models') return res.end(JSON.stringify({ data: catalog }));
    let input = '';
    for await (const chunk of req) input += chunk;
    calls.push(JSON.parse(input));
    res.end(JSON.stringify({ model: 'v1', usage: { prompt_tokens: 100, completion_tokens: 50 },
      choices: [{ message: { content: 'A short suggestion' } }] }));
  }));
  const { identity, admit, trust } = authority();
  const model = metadata('v1', 100000, 200000);
  const policy = new InferencePolicy({ file: ':memory:', now: () => now });
  t.after(() => policy.close());
  const library = { ...trust, evaluate: async () => model };
  const host = await listen(t, createServer({ providers: [], customProviderStore: store,
    identityClient: { get: async () => identity }, autoRouting: {
      policy, bridgeUrl: await checker(t), assess: assessed, library } }));
  const post = async (path, body) => {
    const response = await fetch(host + path, { method: 'POST', headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body) });
    return { status: response.status, data: await response.json() };
  };
  const added = await post('/api/providers/custom', { label: 'Library', base_url: base, library: true });
  assert.equal(added.status, 201);
  assert.equal(added.data.count, 2);
  assert.deepEqual(await (await fetch(host + '/api/providers')).json(), []);
  assert.equal((await post('/api/inference', preferences)).status, 200);
  const ask = () => post('/v1/chat/completions', { model: 'auto', session_id: 'abc',
    messages: [{ role: 'user', content: 'Summarise a synthetic example' }] });
  assert.equal((await ask()).status, 503);
  assert.equal(calls.length, 0);
  const [descriptor] = (await store.registry(library)).list();
  assert.equal(descriptor.models.length, 1);
  admit(descriptor, 'v1');
  const restricted = await post('/api/chat', {
    session_id: 'abc', model: 'auto', prompt: 'Private material stays local',
  });
  assert.equal(restricted.status, 503);
  assert.equal(calls.length, 0);
  const result = await ask();
  assert.equal(result.status, 200);
  assert.equal(result.data.model, 'v1');
  assert.equal(calls[0].model, 'v1');
  assert.equal(calls[0].max_tokens, 512);
  assert.equal(policy.used(), 20);
  assert.equal(policy.summary().history[0].measured, 1);
  const [history] = policy.summary().history;
  assert.deepEqual([history.task, history.model, history.correct, history.grade, history.abstentions],
    ['chat', 'v1', 98, 190, 10]);
  assert.ok(!JSON.stringify(policy.summary()).includes('synthetic example'));
  catalog = [];
  await post('/api/inference/refresh', {});
  assert.equal((await ask()).status, 503);
  assert.equal(calls.length, 1);
});
