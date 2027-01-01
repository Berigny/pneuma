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
import { OpenAiApiProvider } from '../src/providers/openaiApi.js';
import { measureWorker } from '../src/liveEvaluation.js';
import { PiiVault } from '../src/pii.js';
import { taskBoard, taskPerformance, jobValue } from '../src/leaderboard.js';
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

function grant(record, task = 'chat') {
  const { instanceId, sponsorId, providerId, modelId, descriptorDigest, baselineDigest } = record;
  return { instanceId, sponsorId, providerId, modelId, descriptorDigest, baselineDigest, task, expiresAt: now + 120000 };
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
  const remoteGrants = [...records.values()].flatMap(a => [grant(a), grant(a, 'correction')]);
  return { registry, policy, assess, calls, records, remoteGrants };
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

function scriptedAnswer(body) {
  const question = body.messages[0].content;
  if (body.max_tokens === 32) {
    if (question.includes('No bell') || question.includes('unresolved')) return 'HOLD';
    return /(?:word |-> |list: |\[)([a-z]+)(?:\.|, [a-z]+|\])?$/m.exec(question)?.[1] ?? 'unknown';
  }
  return question.match(/\[PII-[A-Z]+-[a-f0-9]+\]/g)?.join(' ') ?? 'A short suggestion';
}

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
      choices: [{ message: { content: scriptedAnswer(calls.at(-1)) } }] }));
  }));
  const { identity, admit, trust, records } = authority();
  const remoteGrants = [];
  const model = metadata('v1', 100000, 200000);
  const policy = new InferencePolicy({ file: ':memory:', now: () => now });
  t.after(() => policy.close());
  const library = { ...trust, evaluate: async () => model };
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  let record;
  const evaluations = { publicKey, read: async () => record };
  const piiVault = new PiiVault({ dir: null });
  piiVault.registerTerm('North Quay');
  const host = await listen(t, createServer({ piiVault, providers: [], customProviderStore: store,
    identityClient: { get: async () => identity }, autoRouting: {
      policy, bridgeUrl: await checker(t), evaluations, library, remoteGrants } }));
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
  assert.equal((await ask()).status, 503);
  const registry = await store.registry(library);
  const unsigned = new AutoRouter({ registry, policy, assess: assessed, bridgeUrl: await checker(t) });
  assert.deepEqual(await unsigned.rank('chat'), []);
  const trial = { registry, providerId: descriptor.id, modelId: 'v1', task: 'chat', context: 4096,
    privateKey, now: () => now };
  await assert.rejects(measureWorker(trial), /not authorised/);
  assert.equal(calls.length, 0);
  const result1 = await measureWorker({ ...trial, allowance: 6000 });
  assert.equal(result1.report.passed, true);
  record = result1.record;
  assert.equal(calls.length, 6);
  calls.length = 0;
  // Even a passing evaluation plus a valid admission grants no disclosure.
  assert.equal((await ask()).status, 503);
  assert.equal(calls.length, 0);
  remoteGrants.push(grant(records.get('v1')));
  const checked = new AutoRouter({ registry, policy, evaluations, remoteGrants, bridgeUrl: await checker(t) });
  const [choice] = await checked.rank('chat');
  record = null;
  await assert.rejects(checked.complete(choice, { userPrompt: 'never dispatch' }, async () => {}));
  assert.equal(policy.used(), 0);
  record = result1.record;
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
    ['chat', 'v1', 6, null, 2]);
  assert.equal(history.evaluationDigest, result1.report.evaluationDigest);
  const send = prompt => post('/api/chat', { session_id: 'abc', model: 'auto', prompt });
  const contact = 'visitor@example.org +61 400 123 456';
  assert.equal((await send(contact)).status, 503);
  policy.save({ ...preferences, allowContactTokens: true });
  for (const text of ['Private ' + contact, 'local-only', 'North Quay', 'secret-0123456789abcdef', 'password=example']) {
    assert.equal((await send(text)).status, 503);
  }
  assert.equal(calls.length, 1);
  const masked = await send(contact);
  assert.equal(masked.status, 200);
  assert.equal(masked.data.reply, contact);
  assert.equal(masked.data.pii.restored, 2);
  assert.doesNotMatch(JSON.stringify(calls), /visitor|example\.org|400 123/);
  assert.match(JSON.stringify(calls), /PII-EMAIL/);
  assert.doesNotMatch(JSON.stringify(policy.summary()), /visitor|example|PII-EMAIL/);
  catalog[0].pricing.prompt = '0.000001';
  assert.equal((await ask()).status, 503);
  assert.equal(calls.length, 2);
  assert.ok(!JSON.stringify(policy.summary()).includes('synthetic example'));
  catalog = [];
  await post('/api/inference/refresh', {});
  assert.equal((await ask()).status, 503);
  assert.equal(calls.length, 2);
});

test('switch across providers before disclosure and across turns after uncertain delivery', options, async t => {
  const { trust, admit, identity, records } = authority();
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const proofs = new Map();
  const evaluations = { publicKey, read: async target => proofs.get(target.modelId) };
  let instant = now;
  const policy = new InferencePolicy({ file: ':memory:', now: () => instant });
  t.after(() => policy.close());
  policy.save({ ...preferences, mode: 'cost' });
  const states = {};
  const sent = [];
  const probes = [];
  const adapters = [];
  for (const [id, price] of [['primary', 0], ['secondary', 200000]]) {
    const baseUrl = await listen(t, http(async (req, res) => {
      let input = '';
      for await (const chunk of req) input += chunk;
      if (req.url === '/models') {
        probes.push([id, req.method, input]);
        if (states[id] === 'offline') return res.writeHead(503).end();
        return res.end(JSON.stringify({ data: states[id] === 'missing' ? [] : [{ id }] }));
      }
      const body = JSON.parse(input);
      if (body.max_tokens !== 32) sent.push([id, body.messages]);
      if (states[id] === 'lost') return res.writeHead(503).end('undisclosed provider diagnostic');
      res.end(JSON.stringify({ model: id, choices: [{ message: { content: scriptedAnswer(body) } }] }));
    }));
    const adapter = new OpenAiApiProvider({ id, baseUrl, model: id, apiKey: '' });
    adapter.descriptor = { revision: sha(baseUrl), capabilities: ['text'], cost: null,
      latency: { timeoutMs: 5000 }, models: [metadata(id, price, price)] };
    admit(adapter.describe(), id);
    adapters.push(adapter);
  }
  const registry = new ProviderRegistry({ ...trust, providers: adapters, trustedLocalAdapters: [adapters[0]] });
  for (const { id } of adapters) {
    const { record } = await measureWorker({ registry, providerId: id, modelId: id, task: 'chat',
      context: 4096, privateKey, allowance: 6000, now: () => instant });
    proofs.set(id, record);
  }
  const host = await listen(t, createServer({ providerRegistry: registry,
    identityClient: { get: async () => identity }, autoRouting: { policy, evaluations, remoteGrants: [grant(records.get('secondary'))], bridgeUrl: await checker(t) } }));
  async function ask(prompt = 'A synthetic question') {
    const res = await fetch(host + '/api/chat', { method: 'POST', headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ model: 'auto', session_id: 'synthetic', prompt }) });
    return [res.status, await res.json()];
  }
  for (const status of ['offline', 'missing']) {
    states.primary = status;
    const [code, payload] = await ask();
    assert.equal(code, 200);
    assert.equal(payload.provider, 'secondary');
    assert.equal(payload.route.skipped, 1);
  }
  assert.equal((await ask('Private material'))[0], 503);
  policy.save({ ...preferences, monthly: 0 });
  assert.equal((await ask())[0], 503);
  policy.save(preferences);
  const admission = records.get('secondary');
  records.delete('secondary');
  assert.equal((await ask())[0], 503);
  records.set('secondary', admission);
  states.secondary = 'offline';
  assert.equal((await ask())[0], 503);
  assert.deepEqual(sent.map(x => x[0]), ['secondary', 'secondary']);
  states.primary = 'lost';
  states.secondary = 'ready';
  const [code, reply] = await ask('Do not replay');
  assert.equal(code, 503);
  assert.equal(reply.code, 'delivery-uncertain');
  assert.doesNotMatch(JSON.stringify(reply), /diagnostic/);
  assert.equal(sent.length, 3);
  states.primary = 'ready';
  assert.equal((await ask('New task'))[1].provider, 'secondary');
  assert.doesNotMatch(JSON.stringify(sent.at(-1)), /replay/);
  instant += 60001;
  assert.equal((await ask())[1].provider, 'primary');
  assert.deepEqual(sent.map(x => x[0]), ['secondary', 'secondary', 'primary', 'secondary', 'primary']);
  assert.ok(probes.length > 0 && probes.every(([, method, body]) => method === 'GET' && body === ''));
  assert.equal(policy.summary().history.find(h => h.provider === 'primary').failures, 1);
});

test('remote authority must be unambiguous, current and exact even after ranking', options, async t => {
  const scope = setup(t);
  const remoteGrants = [];
  const router = new AutoRouter({ ...scope, remoteGrants, bridgeUrl: await checker(t) });
  const permit = grant(scope.records.get('fast'));
  for (const override of [{ providerId: 'other' }, { instanceId: 'other' }, { sponsorId: 'other' },
    { task: 'draft' }, { descriptorDigest: 'other' }, { baselineDigest: 'other' }, { expiresAt: now }]) {
    remoteGrants.splice(0, 1, { ...permit, ...override });
    assert.deepEqual(await router.rank('chat'), []);
  }
  remoteGrants.splice(0, 1, permit, permit);
  assert.deepEqual(await router.rank('chat'), []);
  remoteGrants.pop();
  const [route] = await router.rank('chat');
  assert.equal(route.modelId, 'fast');
  await assert.rejects(router.complete(route, { userPrompt: 'A synthetic question' }, async () => {
    remoteGrants.pop();
  }));
  assert.equal(scope.policy.used(), 0);
  assert.deepEqual(scope.calls, []);
});

test('balanced selection responds to failed deliveries only for the same task and revision', options, async t => {
  const scope = setup(t);
  const router = new AutoRouter({ ...scope, bridgeUrl: await checker(t) });
  const [careful] = await router.rank('correction');
  assert.equal(careful.modelId, 'careful');
  const failed = scope.policy.reserve(careful);
  scope.policy.finish(failed, careful, 100, null, true);
  assert.equal((await router.rank('correction'))[0].modelId, 'fast');
  assert.equal((await router.rank('chat'))[0].modelId, 'fast');
  const original = router.assess;
  router.assess = async target => ({ ...await original(target), evaluationDigest: sha('replacement') });
  assert.equal((await router.rank('correction'))[0].modelId, 'careful');
  const [fast] = await router.rank('chat');
  const ok = scope.policy.reserve(fast);
  scope.policy.finish(ok, fast, 86, { prompt_tokens: 40, completion_tokens: 10 }, false);
  const receipt = { written: 'new', reply_id: 'sha256:' + sha('sample'), reply_grade: { score: '336' } };
  scope.policy.attachGrade(failed, receipt);
  scope.policy.attachGrade(ok, { ...receipt, written: 'erased' });
  assert.ok(taskBoard(scope.policy.summary().history).every(row => row.graded === 0));
  scope.policy.attachGrade(ok, receipt);
  scope.policy.attachGrade(ok, { ...receipt, reply_grade: { score: '0' } });
  const rows = taskBoard(scope.policy.summary().history);
  assert.equal(rows.find(row => row.task === 'chat').fullScores, 1);
  assert.equal(rows.find(row => row.task === 'chat').value336, fast.value336);
  assert.ok(fast.value336 < fast.performance.taskPoints);
  assert.equal(rows.find(row => row.task === 'correction').graded, 0);
  assert.ok(!JSON.stringify(rows).includes(receipt.reply_id));
});

test('cost per full result respects price and quality without inventing evidence grades', () => {
  const input = { correct: 10, cases: 10, cost: 8, calls: 10, delivered: 10 };
  assert.deepEqual(taskPerformance(input), { taskPoints: 336, expectedPPM: 1000000, costPerFull: 8 });
  assert.equal(taskPerformance({ ...input, correct: 5 }).costPerFull, 16);
  assert.equal(taskPerformance({ ...input, correct: 0 }).costPerFull, null);
  assert.equal(taskPerformance({ ...input, cost: 0 }).costPerFull, 0);
  assert.equal(jobValue(1000000, 0, 0), 336);
  assert.equal(jobValue(1000000, 20, 20), 168);
  assert.equal(jobValue(1000000, 21, 20), null);
  assert.ok(jobValue(990000, 10, 100) > jobValue(880000, 15, 100));
  assert.throws(() => taskPerformance({ ...input, delivered: 11 }));
});

test('a named library restricts task ranking without granting unevaluated tiers', options, async t => {
  const scope = setup(t);
  const bridgeUrl = await checker(t);
  const { instanceId: instance_id, sponsorId: sponsor } = scope.records.get('fast');
  const combo = (id, models) => ({ id, label: id, steps: models.map(modelId => ({ providerId: 'fixture', modelId })) });
  const host = await listen(t, createServer({ providerRegistry: scope.registry,
    combos: [combo('within', ['careful', 'fast']), combo('only', ['careful', 'unreviewed']),
      combo('unknown', ['unreviewed']), { id: 'custom', label: 'Custom',
        steps: [{ providerId: 'fixture', modelId: 'fast', options: { level: 2 } }] }],
    identityClient: { get: async () => ({ instance_id, sponsor, record_id: 'current' }) },
    autoRouting: { ...scope, bridgeUrl },
  }));
  const inventory = await (await fetch(host + '/api/providers')).json();
  assert.deepEqual(inventory.filter(row => row.id.startsWith('auto:')).map(row => row.id),
    ['auto:within', 'auto:only', 'auto:unknown']);
  const ask = id => fetch(host + '/api/chat', { method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ model: 'auto:' + id, session_id: 'trial', prompt: 'List the synthetic notes.' }) });
  assert.equal((await (await ask('within')).json()).model_id, 'fast');
  assert.equal((await (await ask('only')).json()).model_id, 'careful');
  assert.equal((await ask('unknown')).status, 503);
  scope.policy.save({ ...preferences, automatic: false });
  assert.equal((await ask('within')).status, 503);
  assert.deepEqual(scope.calls.map(row => row.modelName), ['fast', 'careful']);
});
