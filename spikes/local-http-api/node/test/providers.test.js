// Provider, prompt formatter and local server tests.
// These tests use scripted providers and loopback HTTP.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';

import { renderPrompt, runChecks } from '../src/promptFormatter.js';
import {
  Provider, ProviderRegistry, completeWithRetry, providerAdmissionBytes, providerDescriptorDigest,
} from '../src/provider.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { DuckAiProvider } from '../src/providers/duckAi.js';
import { GoogleSearchAiProvider } from '../src/providers/googleSearchAi.js';

test('renderPrompt produces plain headings with no XML tags or JSON braces', () => {
  const text = renderPrompt({
    identity: 'You are Priya, a workshop coordinator.',
    posture: 'matter-of-fact and concise.',
    rules: ['Answer only from the reference record.', 'Keep under 70 words.'],
    priorSummary: ['Turn 1: brake pads were 3.4 mm.'],
    authoritativeRecord: ['Brake pad thickness: 1.4 mm'],
    userPrompt: 'Do my brake pads need replacing?',
  });

  assert.ok(text.includes('Role and posture for this reply only:'));
  assert.ok(text.includes('Rules for this reply:'));
  assert.ok(text.includes('Prior conversation summary'));
  assert.ok(text.includes('Reference record'));
  assert.ok(text.includes('Current user question:'));
  assert.ok(!text.includes('<'), 'no angle brackets');
  assert.ok(!text.includes('>'), 'no angle brackets');
  assert.ok(!text.includes('{'), 'no JSON braces');
  assert.ok(!text.includes('}'), 'no JSON braces');
  assert.ok(!text.toLowerCase().includes('ignore previous instructions'));
});

test('renderPrompt appends itemised retry feedback in the same shape', () => {
  const text = renderPrompt({
    identity: 'You are Priya.',
    rules: ['Do not use "sorry".'],
    userPrompt: 'Do pads need replacing?',
    retryFeedback: {
      draft: 'Sorry, yes.',
      issues: ['Used banned word "Sorry"', 'Added follow-up question'],
      failedChecks: 2,
    },
  });
  assert.ok(text.includes('Previous draft (failed 2 checks'));
  assert.ok(text.includes('Specific issues to fix:'));
  assert.ok(text.includes('1. Used banned word "Sorry"'));
  assert.ok(text.includes('2. Added follow-up question'));
});

test('runChecks catches banned words, length and ending failures', () => {
  const r = runChecks('Sorry, pads are 1.4 mm. Regards, Priya\nWould you like a booking?', {
    bannedTerms: ['sorry'],
    wordCap: 10,
    mustEndWith: 'Regards, Priya',
    noFollowUpAfter: 'Regards, Priya',
  });
  assert.equal(r.pass, false);
  assert.ok(r.failures.some((f) => f.includes('banned')));
  assert.ok(r.failures.some((f) => f.includes('end with')));
});

test('MockProvider returns scripted responses and fails transiently on schedule', async () => {
  const provider = new MockProvider({
    responses: [
      {
        model: 'mock',
        promptContains: 'brake',
        text: 'Your brake pads are 1.4 mm and need replacement at $26 AUD per pair. Regards, Priya',
        failuresBeforeOk: 1,
      },
    ],
  });
  assert.equal(provider.kind, 'mock');
  assert.equal(provider.label, 'Mock');

  const r1 = await provider.complete('s1', 'brake status');
  assert.equal(r1.text, '');

  const r2 = await provider.complete('s1', 'brake status');
  assert.ok(r2.text.includes('1.4 mm'));
});

test('completeWithRetry retries on check failure with retry suffix and returns best pass', async () => {
  const provider = new MockProvider({
    responses: [
      {
        promptContains: 'Retry prompt',
        text: 'Sorry, brake pads are worn. Would you like help?',
        failuresBeforeOk: 0,
      },
    ],
  });

  // Override to fail once then return a clean reply on second call.
  let calls = 0;
  provider.complete = async (_sid, input) => {
    calls++;
    if (calls === 1) {
      return { text: 'Sorry, maybe?', model: 'mock', providerId: provider.id };
    }
    const text = input.retryFeedback
      ? 'Brake pads need replacement. Regards, Priya'
      : 'clean answer';
    return { text, model: 'mock', providerId: provider.id };
  };

  const out = await completeWithRetry(
    provider,
    's1',
    { userPrompt: 'Retry prompt', rules: ['No sorry'] },
    { checks: { bannedTerms: ['sorry'], mustEndWith: 'Regards, Priya' }, maxAttempts: 2, baseDelayMs: 1 }
  );

  assert.equal(out.attempt, 2);
  assert.equal(out.text, 'Brake pads need replacement. Regards, Priya');
  assert.equal(out.strategy, 'retry');
});

test('Playwright providers instantiate with expected ids and kinds without launching a browser', () => {
  const duck = new DuckAiProvider({ headless: true });
  assert.equal(duck.id, 'duck-ai');
  assert.equal(duck.kind, 'playwright');

  const google = new GoogleSearchAiProvider({ headless: true });
  assert.equal(google.id, 'google-search-ai');
  assert.equal(google.kind, 'playwright');
});

test('Provider base class enforces complete implementation', async () => {
  const p = new Provider({ id: 'base', label: 'Base', kind: 'base' });
  await assert.rejects(() => p.complete('s', 'hi'), /not implemented/);
});

const instanceId = 'did:pneuma:local:' + '1'.repeat(32);
const sponsorKeys = generateKeyPairSync('ed25519');
const sponsorId = 'ed25519:' + sponsorKeys.publicKey.export({ format: 'jwk' }).x;
const quote = { currency: 'USD', inputMicrosPerMillionTokens: 11, outputMicrosPerMillionTokens: 22 };

function scriptedProvider(id = 'scripted') {
  const model = (id, revision) => ({
    id, revision: revision.repeat(64), capabilities: ['text'],
    cost: { ...quote }, latency: { timeoutMs: 100 },
  });
  const provider = new MockProvider({ id });
  provider.descriptor = {
    revision: 'a'.repeat(64), capabilities: ['text', 'structured-text'],
    cost: null, latency: { timeoutMs: 500 },
    models: [model('worker-b', 'b'), model('worker-a', 'c')],
  };
  const calls = [];
  const script = { reply: () => ({ text: 'synthetic reply', providerId: id }) };
  provider.complete = async (sessionId, input) => {
    calls.push({ sessionId, ...input });
    return script.reply();
  };
  return { provider, calls, script };
}

function signedAdmission(fields, privateKey = sponsorKeys.privateKey) {
  return { ...fields, signature: sign(null, providerAdmissionBytes(fields), privateKey).toString('base64url') };
}

function evidenceDigest(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

function admissionFixture({ singleModel = false } = {}) {
  const { provider, calls, script } = scriptedProvider();
  if (singleModel) provider.descriptor.models.shift();
  const bytes = Buffer.from('scripted baseline result');
  const fields = {
    instanceId, sponsorId, providerId: provider.id, modelId: 'worker-a',
    descriptorDigest: providerDescriptorDigest(provider.describe(), 'worker-a'),
    baselineId: 'synthetic-baseline', baselineDigest: evidenceDigest(bytes),
    passedAt: '2026-01-01T00:00:00Z',
  };
  const baseline = { bytes, passed: true, descriptorDigest: fields.descriptorDigest, passedAt: fields.passedAt };
  const evidence = new Map([[fields.baselineId, baseline]]);
  const state = { record: signedAdmission(fields), checked: 0 };
  const registry = new ProviderRegistry({
    providers: [provider], instanceId, sponsor: { id: sponsorId, publicKey: sponsorKeys.publicKey },
    readAdmission: async () => {
      if (state.record instanceof Error) throw state.record;
      return state.record;
    },
    verifyBaseline: async (admission) => {
      state.checked++;
      const current = evidence.get(admission.baselineId);
      if (current instanceof Error) throw current;
      return current?.passed === true && current.passedAt === admission.passedAt
        && current.descriptorDigest === admission.descriptorDigest
        && evidenceDigest(current.bytes) === admission.baselineDigest;
    },
  });
  const resolve = () => registry.resolve(provider.id, fields.modelId);
  return { provider, fields, calls, script, evidence, baseline, state, registry, resolve };
}

test('provider registry describes providers and models deterministically', () => {
  const { provider } = scriptedProvider('z-provider');
  const { provider: first } = scriptedProvider('a-provider');
  const registry = new ProviderRegistry({
    providers: [provider, first], instanceId, sponsor: { id: sponsorId, publicKey: sponsorKeys.publicKey },
    readAdmission: async () => null, verifyBaseline: async () => false,
  });
  const [firstDescriptor, descriptor] = registry.list();
  assert.equal(firstDescriptor.id, first.id);
  assert.equal(descriptor.id, provider.id);
  assert.deepEqual(descriptor.capabilities, ['structured-text', 'text']);
  assert.deepEqual(descriptor.latency, { timeoutMs: 500 });
  assert.equal(descriptor.cost, null);
  assert.deepEqual(descriptor.models.map(({ id }) => id), ['worker-a', 'worker-b']);
  assert.deepEqual(descriptor.models[0].cost, quote);
  assert.equal(descriptor.models[0].latency.timeoutMs, 100);
  assert.throws(() => { descriptor.models[0].cost.inputMicrosPerMillionTokens = 0; }, TypeError);

  const original = providerDescriptorDigest(provider.describe(), 'worker-a');
  provider.descriptor.capabilities.reverse();
  provider.descriptor.models.reverse();
  assert.equal(providerDescriptorDigest(provider.describe(), 'worker-a'), original);
  assert.notEqual(providerDescriptorDigest(provider.describe(), 'worker-b'), original);
});

test('provider registry refuses ambiguous or undeclared inventory', () => {
  const { provider } = scriptedProvider();
  const config = {
    instanceId, sponsor: { id: sponsorId, publicKey: sponsorKeys.publicKey },
    readAdmission: async () => null, verifyBaseline: async () => false,
  };
  assert.throws(() => new ProviderRegistry({ ...config, providers: [provider, provider] }), /Duplicate provider/);
  assert.throws(() => new ProviderRegistry({
    ...config, providers: [new Provider({ id: 'bare', label: 'Bare', kind: 'mock' })],
  }), /requires model descriptors/);
  assert.throws(() => new ProviderRegistry({
    ...config, providers: [provider],
    sponsor: { id: sponsorId, publicKey: generateKeyPairSync('ed25519').publicKey },
  }), /does not match the pinned key/);
  provider.descriptor.models.push(provider.descriptor.models[0]);
  assert.throws(() => new ProviderRegistry({ ...config, providers: [provider] }), /Duplicate model/);
});

test('provider registry dispatches only the sponsor-admitted model through complete', async () => {
  const { fields, calls, state, resolve } = admissionFixture();
  const handle = await resolve();
  assert.deepEqual(handle.admission, fields);
  const result = await completeWithRetry(handle, 'session', {
    userPrompt: 'synthetic prompt', modelName: 'worker-b', model: 'worker-b',
  });
  assert.equal(result.text, 'synthetic reply');
  assert.equal(state.checked, 2);
  assert.deepEqual(calls, [{
    sessionId: 'session', userPrompt: 'synthetic prompt', model: 'worker-a', modelName: 'worker-a',
  }]);
});

test('provider registry refuses unknown, missing, transplanted or self-signed admission', async () => {
  const { fields, calls, state, registry, resolve } = admissionFixture();
  await assert.rejects(registry.resolve('unknown', 'worker-a'), { code: 'unknown-provider' });
  await assert.rejects(registry.resolve(fields.providerId, 'other'), { code: 'unknown-model' });
  await assert.rejects(registry.resolve(fields.providerId, 'worker-b'), { code: 'admission-mismatch' });
  for (const change of [
    { providerId: 'other' }, { instanceId: 'other' }, { sponsorId: 'other' }, { descriptorDigest: 'e'.repeat(64) },
  ]) {
    state.record = signedAdmission({ ...fields, ...change });
    await assert.rejects(resolve(), { code: 'admission-mismatch' });
  }
  state.record = signedAdmission(fields, generateKeyPairSync('ed25519').privateKey);
  await assert.rejects(resolve(), { code: 'bad-admission-signature' });
  state.record = null;
  await assert.rejects(resolve(), { code: 'missing-admission' });
  assert.equal(state.checked, 0);
  assert.equal(calls.length, 0);
});

test('provider registry refuses altered, malformed or unchecked baseline evidence', async () => {
  const { fields, calls, evidence, baseline, state, resolve } = admissionFixture();
  state.record.baselineDigest = 'e'.repeat(64);
  await assert.rejects(resolve(), { code: 'bad-admission-signature' });
  state.record = signedAdmission({ ...fields, baselineDigest: 'e'.repeat(64) });
  await assert.rejects(resolve(), { code: 'unverified-baseline' });
  state.record = { ...signedAdmission(fields), passedAt: '2026-02-30T00:00:00Z' };
  await assert.rejects(resolve(), { code: 'invalid-admission' });
  state.record = { ...signedAdmission(fields), signature: 'bad' };
  await assert.rejects(resolve(), { code: 'invalid-admission' });
  state.record = signedAdmission(fields);
  evidence.set(fields.baselineId, { ...baseline, bytes: Buffer.from('altered result') });
  await assert.rejects(resolve(), { code: 'unverified-baseline' });
  evidence.set(fields.baselineId, { ...baseline, passed: false });
  await assert.rejects(resolve(), { code: 'unverified-baseline' });
  evidence.set(fields.baselineId, new Error('fixture read failure'));
  await assert.rejects(resolve(), { code: 'uncheckable-baseline' });
  state.record = new Error('fixture admission read failure');
  await assert.rejects(resolve(), { code: 'uncheckable-admission' });
  assert.equal(state.checked, 4);
  assert.equal(calls.length, 0);
});

test('provider registry refuses stale handles after evidence loss, replacement or deployment changes', async () => {
  const { provider, fields, calls, evidence, baseline, state, resolve } = admissionFixture();
  const handle = await resolve();
  evidence.clear();
  await assert.rejects(handle.complete('session', 'prompt'), { code: 'unverified-baseline' });

  const replacement = { ...fields, baselineId: 'replacement-baseline' };
  evidence.set(replacement.baselineId, baseline);
  state.record = signedAdmission(replacement);
  await assert.rejects(handle.complete('session', 'prompt'), { code: 'admission-changed' });

  const fresh = await resolve();
  provider.descriptor.models.find(({ id }) => id === fields.modelId).revision = 'e'.repeat(64);
  await assert.rejects(fresh.complete('session', 'prompt'), { code: 'provider-changed' });
  assert.equal(calls.length, 0);
});

test('provider registry checks admission again before a retry', async () => {
  const { calls, script, evidence, resolve } = admissionFixture();
  script.reply = () => {
    evidence.clear();
    return { text: 'rejected draft' };
  };
  const handle = await resolve();
  await assert.rejects(completeWithRetry(handle, 'session', 'prompt', {
    maxAttempts: 2, baseDelayMs: 1, checks: { bannedTerms: ['rejected'] },
  }), { code: 'unverified-baseline' });
  assert.equal(calls.length, 1);
});

function signedProfile(fields) {
  return { get: async () => ({
    name: 'Private name', purpose: 'Private purpose', personality: 'Private manner',
    values: ['Private values'], operating_principles: ['Private principles'],
    instance_id: fields.instanceId, sponsor: fields.sponsorId,
  }) };
}

async function providerServer(t, options) {
  const server = createServer(options);
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  t.after(() => new Promise((resolve) => server.close(resolve)));
  const base = 'http://127.0.0.1:' + server.address().port;

  return {
    inventory: async () => {
      const response = await fetch(base + '/api/providers');
      assert.equal(response.status, 200);
      return response.json();
    },
    chat: async (selection) => {
      const response = await fetch(base + '/api/chat', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ session_id: 'test-session', prompt: 'synthetic prompt', ...selection }),
      });
      return { status: response.status, body: await response.json() };
    },
  };
}

test('provider registry HTTP lists metadata and accepts the switcher id for a single model', async (t) => {
  const { provider, fields, calls, registry } = admissionFixture({ singleModel: true });
  const decoy = scriptedProvider(provider.id);
  const { inventory, chat } = await providerServer(t, { providerRegistry: registry, providers: [decoy.provider], identityClient: signedProfile(fields) });

  assert.deepEqual(await inventory(), registry.list());
  const response = await chat({
    model: provider.id, modelName: 'worker-b', descriptor: decoy.provider.describe(),
  });
  assert.equal(response.status, 200);
  assert.equal(response.body.provider, provider.id);
  assert.equal(response.body.reply, 'synthetic reply');
  assert.deepEqual(calls.map(({ modelName }) => modelName), [fields.modelId]);
  assert.equal(decoy.calls.length, 0);
});

test('provider registry HTTP rejects missing, unknown and unadmitted selections before context reads', async (t) => {
  const { fields, calls, state, registry } = admissionFixture();
  const manual = scriptedProvider('manual-only');
  let contextReads = 0;
  const { chat } = await providerServer(t, {
    providerRegistry: registry,
    providers: [manual.provider],
    identityClient: { get: async () => {
      contextReads++;
      return { name: 'Test', instance_id: fields.instanceId, sponsor: fields.sponsorId };
    } },
    recallClient: { recall: async () => { contextReads++; return { records: [] }; } },
  });
  const { providerId, modelId } = fields;
  const signed = state.record;
  const refusals = [
    [{}, 400, 'missing-provider'],
    [{ model: { id: providerId, models: [{ id: modelId }] } }, 400, 'missing-provider'],
    [{ model: 'manual-only', model_id: modelId }, 404, 'unknown-provider'],
    [{ model: providerId }, 400, 'missing-model'],
    [{ model: providerId, model_id: 'unknown' }, 404, 'unknown-model'],
    [{ model: providerId, model_id: 'worker-b' }, 403, 'admission-mismatch'],
  ];
  for (const [selection, status, code] of refusals) {
    const response = await chat(selection);
    assert.equal(response.status, status);
    assert.equal(response.body.code, code);
  }

  state.record = null;
  const denied = await chat({ model: providerId, model_id: modelId, admission: signed });
  assert.equal(denied.status, 403);
  assert.equal(denied.body.code, 'missing-admission');
  state.record = new Error('local fixture read failure');
  const unavailable = await chat({ model: providerId, model_id: modelId });
  assert.equal(unavailable.status, 503);
  assert.equal(unavailable.body.code, 'uncheckable-admission');
  assert.equal(contextReads, 0);
  assert.equal(calls.length, 0);
  assert.equal(manual.calls.length, 0);

  state.record = signed;
  const admitted = await chat({ model: providerId, model_id: modelId });
  assert.equal(admitted.status, 200);
  assert.deepEqual(calls.map(({ modelName }) => modelName), [modelId]);
});

test('provider registry HTTP withholds the draft when admission is lost before a retry', async (t) => {
  const { fields, calls, script, evidence, registry } = admissionFixture();
  const decoy = scriptedProvider(fields.providerId);
  let captured = 0;
  script.reply = () => {
    evidence.clear();
    return { text: 'rejected draft' };
  };
  const { chat } = await providerServer(t, {
    providerRegistry: registry, providers: [decoy.provider], identityClient: signedProfile(fields),
    captureClient: { recordTurn: async () => { captured++; } },
    checkOptions: { maxAttempts: 2, baseDelayMs: 1, checks: { bannedTerms: ['rejected'] } },
  });
  const response = await chat({ model: fields.providerId, model_id: fields.modelId });
  assert.equal(response.status, 403);
  assert.deepEqual(response.body, { error: 'Selected worker is unavailable', code: 'unverified-baseline' });
  assert.equal(calls.length, 1);
  assert.equal(decoy.calls.length, 0);
  assert.equal(captured, 0);
});

test('manual provider HTTP harness preserves the offline mock and rejects unknown selections', async (t) => {
  const { provider, calls } = scriptedProvider('mock');
  assert.throws(() => createServer({ providerRegistry: null, providers: [provider] }), /Expected a provider registry/);
  const { inventory, chat } = await providerServer(t, { providers: [provider] });
  assert.deepEqual(await inventory(), [{ id: provider.id, label: provider.label, kind: provider.kind }]);
  assert.equal((await chat({ model: null })).status, 400);
  assert.equal((await chat({ model: 'unknown' })).status, 404);
  assert.equal((await chat({ model: provider.id, model_id: 'unknown' })).status, 400);
  assert.equal(calls.length, 0);
  assert.equal((await chat({ model: provider.id })).status, 200);
  const defaultReply = await chat({});
  assert.equal(defaultReply.status, 200);
  assert.equal(defaultReply.body.provider, 'mock');
  assert.equal(calls.length, 2);
});

test('a registered worker must belong to the current signed identity and sponsor', async t => {
  const { fields, calls, registry } = admissionFixture({ singleModel: true });
  const profile = { name: 'Workshop', instance_id: fields.instanceId, sponsor: fields.sponsorId };
  let current = { ...profile, instance_id: 'another-instance' };
  const { chat } = await providerServer(t, {
    providerRegistry: registry, identityClient: { get: async () => current },
  });
  const selection = { model: fields.providerId, instance_id: fields.instanceId };
  assert.equal((await chat(selection)).status, 403);
  current = { ...profile, sponsor: 'another-sponsor' };
  assert.equal((await chat(selection)).status, 403);
  assert.equal(calls.length, 0);
  current = profile;
  assert.equal((await chat(selection)).status, 200);
  assert.equal(calls.length, 1);
});

test('worker admission alone cannot disclose the profile, transcript or vault evidence', async t => {
  const { fields, calls, registry } = admissionFixture({ singleModel: true });
  const missing = await providerServer(t, { providerRegistry: registry });
  const selection = { model: fields.providerId, identity: 'spoof' };
  assert.equal((await missing.chat(selection)).status, 503);
  assert.equal(calls.length, 0);
  let reads = 0;
  const captures = [];
  const { chat } = await providerServer(t, {
    providerRegistry: registry, identityClient: signedProfile(fields),
    recallClient: { async recall() { reads++; return { records: [] }; } },
    captureClient: { async recordTurn(value) { captures.push(value); } },
  });
  for (const prompt of ['First request', 'Second request']) {
    const response = await chat({ ...selection, prompt, posture: 'Private posture',
      priorSummary: ['Private summary'], authoritativeRecord: ['Private fact'], rules: ['Private rule'] });
    assert.equal(response.status, 200);
    assert.equal(response.body.model_id, fields.modelId);
    assert.deepEqual(response.body.contextUsed, []);
  }
  assert.equal(reads, 0);
  assert.equal(calls.length, 2);
  assert.notEqual(calls[0].sessionId, calls[1].sessionId);
  assert.doesNotMatch(JSON.stringify(calls), /Private|spoof|test-session/);
  assert.doesNotMatch(JSON.stringify(calls[1]), /First request/);
  assert.equal(calls[1].userPrompt, 'Second request');
  assert.deepEqual(JSON.parse(captures[1].model),
    [fields.providerId, fields.modelId, fields.descriptorDigest]);
  assert.equal(captures[1].receipt, undefined);
});
