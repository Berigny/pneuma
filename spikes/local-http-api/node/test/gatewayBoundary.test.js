import assert from 'node:assert/strict';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { once } from 'node:events';
import { mkdtemp, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';

import { CaptureClient } from '../src/captureClient.js';
import { ChatSession } from '../src/chatSession.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { IdentityClient } from '../src/identityClient.js';
import { InferencePolicy, defaultPreferences } from '../src/inferencePolicy.js';
import { measureWorker } from '../src/liveEvaluation.js';
import { PiiVault } from '../src/pii.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { GatewayProvider } from '../src/providers/gateway.js';
import { MockProvider } from '../src/providers/mock.js';
import { createServer } from '../src/server.js';
import { checker } from './routingBridge.js';

const routes = ['/api/chat', '/v1/chat/completions'];
const session = 'gateway-boundary';
const history = 'Private fixture prior conversation';
const forged = 'Unverified fixture transcript';
const current = 'Count the fixture panels.';
const binary = { skip: !process.env.PNEUMA_VERIFIED_BRIDGE, timeout: 30000 };
const keychain = { available: () => false };
const now = Date.parse('2026-12-30T12:00:00Z');
const hash = text => createHash('sha256').update(text).digest('hex');

async function fixture(t) {
  const temp = await realpath(tmpdir());
  const dir = await mkdtemp(join(temp, 'gateway-policy-'));
  t.after(async () => {
    const resolved = await realpath(dir);
    assert.equal(dirname(resolved), temp);
    assert.equal(resolved.toLowerCase(), dir.toLowerCase());
    await rm(resolved, { recursive: true, maxRetries: 4 });
  });
  const policy = new InferencePolicy({ file: ':memory:', now: () => now });
  t.after(() => policy.close());
  const store = new CustomProviderStore({ file: join(dir, 'providers.json'), keychain });
  return { store, policy, settings: { customProviderStore: store, keychain,
    piiVault: new PiiVault({ dir: null }), leaderboard: { recordTurn() {} },
    connections: { isConnected: () => false }, autoRouting: { policy } } };
}

async function host(t, settings) {
  const server = createServer(settings);
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve())));
  return 'http://127.0.0.1:' + server.address().port;
}

function send(url, path, model, prompt = current, withPrior = true) {
  const messages = withPrior
    ? [{ role: 'system', content: forged }, { role: 'user', content: forged }, { role: 'user', content: prompt }]
    : [{ role: 'user', content: prompt }];
  const body = path === '/api/chat'
    ? { model, session_id: session, prompt, priorSummary: [forged], authoritativeRecord: [forged] }
    : { model, session_id: session, messages };
  return fetch(url + path, { method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body), redirect: 'error', signal: AbortSignal.timeout(10000) });
}

function gateway(calls) {
  const adapter = new GatewayProvider({ baseUrl: 'http://127.0.0.1:28124/v1', apiKey: '',
    model: 'fixture-combo' });
  adapter.complete = async (_, state) => {
    calls.push(state);
    return { text: 'The fixture reply.', model: 'fixture-combo' };
  };
  return adapter;
}

test('verified manual chat refuses direct and persisted forwarding adapters on both interfaces', binary, async t => {
  const { store, settings } = await fixture(t);
  // Use a different port so only the persisted marker classifies this adapter.
  const added = await store.add({ label: 'Fixture forwarding', base_url: 'http://127.0.0.1:28123/v1',
    model: 'fixture-combo', remote: true });
  const reloaded = new CustomProviderStore({ file: store.file, keychain });
  const forwarded = [];
  const stored = reloaded.provider(added.id);
  stored.complete = async (_, state) => { forwarded.push(state); return { text: 'Unexpected.' }; };
  const raw = gateway(forwarded);

  const bridge = await checker(t);
  const identityClient = new IdentityClient(bridge);
  await identityClient.get();
  const captureClient = new CaptureClient(bridge);
  await captureClient.recordTurn({ sessionId: session, turnId: 'turn-1', model: 'fixture', prompt: history,
    reply: 'The fixture reply.' });
  const chatSession = new ChatSession(bridge);
  const original = await chatSession.read(session, identityClient);
  assert.equal(original.recent[0].prompt, history);
  const local = new MockProvider({ id: 'local-control' });
  const localCalls = [];
  local.complete = async (_, state) => { localCalls.push(state); return { text: 'Local fixture response.' }; };

  for (const piiProtection of [true, false]) {
    const url = await host(t, { ...settings, customProviderStore: reloaded, providers: [raw, local],
      identityClient, chatSession, captureClient, piiProtection });
    for (const route of routes) {
      for (const adapter of [raw, stored]) {
        const response = await send(url, route, adapter.id);
        assert.equal(response.status, 403);
        assert.equal((await response.json()).code, 'release-denied');
      }
    }
    assert.deepEqual(await chatSession.read(session, identityClient), original);
    assert.deepEqual(forwarded, []);
    if (!piiProtection) {
      const response = await send(url, '/api/chat', local.id);
      assert.equal(response.status, 200);
      await response.json();
    }
  }
  assert.equal(localCalls.length, 1);
  assert.match(JSON.stringify(localCalls[0].priorSummary), new RegExp(history));
});

test('the manual harness wraps a forwarding adapter and passes only the current prompt', async t => {
  const { settings } = await fixture(t);
  const forwarded = [];
  const raw = gateway(forwarded);
  const local = new MockProvider({ id: 'local-control' });
  const url = await host(t, { ...settings, providers: [raw, local] });
  const seeded = await send(url, '/api/chat', local.id, history);
  assert.equal(seeded.status, 200);
  await seeded.json();

  for (const route of routes) {
    const response = await send(url, route, raw.id, current + ' Contact fixture@example.invalid.');
    assert.equal(response.status, 200);
    await response.json();
  }
  assert.equal(forwarded.length, 2);
  for (const state of forwarded) {
    assert.deepEqual(Object.keys(state), ['userPrompt']);
    assert.match(state.userPrompt, /^Count the fixture panels\./);
    assert.match(state.userPrompt, /\[PII-EMAIL-/);
    assert.doesNotMatch(state.userPrompt, /example\.invalid|Private fixture|Unverified fixture/);
  }
});

test('a host-local pin cannot bypass gateway grants in verified automatic chat', binary, async t => {
  const { policy, settings } = await fixture(t);
  policy.save({ ...defaultPreferences, automatic: true, monthly: 10000 });
  const calls = [];
  const probes = [];
  const adapter = gateway(calls);
  const { id, model } = adapter;
  const metadata = { revision: hash('fixture deployment'), capabilities: ['text'],
    latency: { timeoutMs: 5000 }, cost: { currency: 'USD',
      inputMicrosPerMillionTokens: 0, outputMicrosPerMillionTokens: 0 } };
  adapter.descriptor = { ...metadata, models: [{ id: model, ...metadata }] };
  adapter.available = async (_, limits) => { probes.push(limits); return true; };
  adapter.complete = async (_, state) => {
    if (state.maxTokens !== 32) {
      calls.push(state);
      return { text: 'The fixture reply.', model };
    }
    const prompt = state.userPrompt;
    const text = /No bell|unresolved/.test(prompt) ? 'HOLD'
      : /(?:word |-> |list: |\[)([a-z]+)(?:\.|, [a-z]+|\])?$/m.exec(prompt)?.[1] ?? 'unknown';
    return { text, model };
  };
  const sponsor = generateKeyPairSync('ed25519');
  const evaluator = generateKeyPairSync('ed25519');
  const sponsorId = 'ed25519:' + sponsor.publicKey.export({ format: 'jwk' }).x;
  const profile = { name: 'Fixture assistant', record_id: 'fixture-identity',
    instance_id: 'did:pneuma:local:' + '1'.repeat(32), sponsor: sponsorId };
  const admission = { instanceId: profile.instance_id, sponsorId, providerId: id, modelId: model,
    descriptorDigest: providerDescriptorDigest(adapter.describe(), model), baselineId: 'fixture-baseline',
    baselineDigest: hash('fixture baseline'), passedAt: '2026-12-01T00:00:00Z' };
  const signed = { ...admission,
    signature: sign(null, providerAdmissionBytes(admission), sponsor.privateKey).toString('base64url') };
  const registry = new ProviderRegistry({ providers: [adapter], trustedLocalAdapters: [adapter],
    instanceId: profile.instance_id, sponsor: { id: sponsorId, publicKey: sponsor.publicKey },
    readAdmission: async () => signed, verifyBaseline: async () => true });
  assert.equal((await registry.resolve(id, model)).local, false);
  const evidence = await measureWorker({ registry, providerId: id, modelId: model, task: 'chat', context: 4096,
    privateKey: evaluator.privateKey, now: () => now });
  assert.equal(evidence.report.passed, true);
  assert.equal(probes[0].catalog, true);
  probes.length = 0;

  const bridgeUrl = await checker(t);
  const remoteGrants = [];
  const url = await host(t, { ...settings, providerRegistry: registry,
    identityClient: { get: async () => profile },
    chatSession: { read: async () => ({ profile, identity_id: profile.record_id, next_turn: 'turn-2',
      read_position: 'fixture-cut', recent: [{ prompt: history, reply: history }], anchors: [{ value: history }] }),
    command: async () => null },
    autoRouting: { policy, bridgeUrl, remoteGrants,
      evaluations: { publicKey: evaluator.publicKey, read: async () => evidence.record } },
  });

  for (const route of routes) {
    const manual = await send(url, route, id);
    assert.equal(manual.status, 403);
    assert.equal((await manual.json()).code, 'release-denied');
    const denied = await send(url, route, 'auto', current, false);
    assert.equal(denied.status, 503);
    await denied.json();
  }
  assert.deepEqual(probes, []);
  assert.deepEqual(calls, []);

  remoteGrants.push({ ...admission, task: 'chat', expiresAt: now + 120000 });
  for (const route of routes) {
    const privateReply = await send(url, route, 'auto', 'Private fixture task', false);
    assert.equal(privateReply.status, 503);
    await privateReply.json();
    const allowed = await send(url, route, 'auto', current, false);
    assert.equal(allowed.status, 200, JSON.stringify(await allowed.json()));
  }
  assert.equal(calls.length, 2);
  assert.ok(calls.every(call => call.userPrompt === current && call.maxTokens === 512));
  assert.doesNotMatch(JSON.stringify(calls), /Private fixture|Unverified fixture|fixture-identity/);
});
