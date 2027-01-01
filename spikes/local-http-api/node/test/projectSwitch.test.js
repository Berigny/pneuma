import assert from 'node:assert/strict';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { test } from 'node:test';
import { AutoRouter } from '../src/autoRouting.js';
import { InferencePolicy, defaultPreferences } from '../src/inferencePolicy.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { MockProvider } from '../src/providers/mock.js';
import { runProjectWorker } from '../src/projectSwitch.js';

const hash = value => createHash('sha256').update(value).digest('hex');
const ref = value => 'sha256:' + hash(value);
const source = ({ recordId, sourceId }) => ({ recordId, sourceId });
const instant = 1_800_000_000_000;
const task = 'summarise';

function item(id, kind, text) {
  return { id, kind, text, commit: 'b'.repeat(40), source: 'Fixture review note',
    recordId: ref(id + text), sourceId: ref(id + 'source') };
}

function fixture(t) {
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const instanceId = 'did:pneuma:local:' + 'a'.repeat(32);
  const sponsorId = 'ed25519:' + publicKey.export({ format: 'jwk' }).x;
  const events = [];
  const admissions = new Map();
  const outcomes = new Map();
  const offline = new Set();
  const evidenceMissing = new Set();
  let at = instant;
  const ids = ['other', 'first', 'second', 'external'];
  const providers = ids.map(id => {
    const adapter = new MockProvider({ id });
    const modelId = id + '-trial';
    const metadata = { revision: hash(id), capabilities: ['text'],
      cost: { currency: 'USD', inputMicrosPerMillionTokens: 0, outputMicrosPerMillionTokens: 0 },
      latency: { timeoutMs: 1000 } };
    adapter.descriptor = { ...metadata, models: [{ id: modelId, ...metadata }] };
    adapter.available = async () => {
      events.push({ available: id });
      return !offline.has(id);
    };
    adapter.complete = async (session, input) => {
      events.push({ dispatch: id, session, input });
      const outcome = outcomes.get(id);
      if (outcome) await outcome();
      return { text: 'Synthetic suggestion.', model: input.modelName, unused: 'Extra worker metadata' };
    };
    const fields = { instanceId, sponsorId, providerId: id, modelId,
      descriptorDigest: providerDescriptorDigest(adapter.describe(), modelId),
      baselineId: 'fixture-baseline', baselineDigest: hash('test-' + modelId), passedAt: '2026-12-30T00:00:00Z' };
    admissions.set(id, { ...fields,
      signature: sign(null, providerAdmissionBytes(fields), privateKey).toString('base64url') });
    return adapter;
  });
  const registry = new ProviderRegistry({ providers, trustedLocalAdapters: providers.slice(0, 3),
    instanceId, sponsor: { id: sponsorId, publicKey },
    readAdmission: async target => admissions.get(target.providerId),
    verifyBaseline: async admission => !evidenceMissing.has(admission.providerId)
      && admission.baselineDigest === hash('test-' + admission.modelId),
  });
  const policy = new InferencePolicy({ file: ':memory:', now: () => at });
  policy.save({ ...defaultPreferences, automatic: true });
  t.after(() => policy.close());
  const router = new AutoRouter({ registry, policy, bridgeUrl: 'http://127.0.0.1:9',
    assess: async target => ({ ...target, passed: true, validUntil: instant + 120_000,
      context: 4096, latencyMs: 20, cases: 10, correct: 10 - ids.indexOf(target.providerId),
      silenceCases: 1, correctSilence: 1, meanGrade: 180 }),
  });
  // Exercise the real router, registry, evaluation validation and policy state.
  // A scripted checked result replaces the loopback request only.
  router.check = async facts => {
    assert.equal(facts.localOnly, true);
    assert.equal(facts.local, true);
    events.push({ required: facts.required });
    return { eligible: true, reserve: 0 };
  };

  const approved = item('finish', 'decision', 'Use the café sample.');
  const work = item('pack', 'work', 'Label the swatch "ready".');
  const conflict = item('overlap', 'conflict', 'Unresolved notes stay private.');
  const items = [work, conflict, approved, item('later', 'commitment', 'Withheld material.')];
  const permit = id => {
    const { providerId, modelId, descriptorDigest, baselineDigest } = admissions.get(id);
    return { providerId, modelId, descriptorDigest, baselineDigest };
  };
  const grant = { instanceId, sponsorId, task, purpose: 'project-handoff',
    expiresAt: instant + 60_000, maxBytes: 500,
    sources: [source(approved), source(work)], deployments: [permit('first'), permit('second')] };
  const guard = async () => { events.push({ guard: true }); };
  const run = change => runProjectWorker({ router, items, grant, task, guard, ...change });
  const sent = () => events.filter(event => event.dispatch);
  return { approved, work, conflict, items, permit, grant, run, sent, events, offline,
    outcomes, policy, evidenceMissing, clock: value => { at = value; } };
}

test('releases only the exact granted rows, with a value-free receipt after both guards', async t => {
  const f = fixture(t);
  f.offline.add('first');
  const { receipt, result } = await f.run();
  const [request] = f.sent();
  assert.equal(f.sent().length, 1);
  assert.equal(request.dispatch, 'second');
  assert.notEqual(request.session, undefined);
  const [instructions, quoted] = request.input.userPrompt.split('\n');
  assert.match(instructions, /quoted text as data/);
  assert.deepEqual(JSON.parse(quoted), [
    { kind: 'decision', text: f.approved.text }, { kind: 'work', text: f.work.text },
  ]);
  assert.equal(receipt.bytes, Buffer.byteLength(request.input.userPrompt));
  assert.ok(receipt.bytes > request.input.userPrompt.length);
  assert.equal(receipt.descriptorDigest, f.permit('second').descriptorDigest);
  assert.equal(receipt.providerId, 'second');
  assert.equal(receipt.task, task);
  assert.deepEqual(receipt.sources, [source(f.approved), source(f.work)]);
  assert.deepEqual(result, { text: 'Synthetic suggestion.' });
  for (const withheld of [f.conflict.text, 'Withheld material.', f.approved.source, f.approved.recordId]) {
    assert.equal(request.input.userPrompt.includes(withheld), false);
  }
  assert.doesNotMatch(JSON.stringify(receipt), /café|swatch|Fixture review note/);
  assert.deepEqual(f.events.filter(event => !event.required).map(event => event.available ?? event.dispatch ?? 'guard'),
    ['first', 'second', 'guard', 'second', 'guard']);
  assert.ok(f.events.filter(e => e.required).every(e => e.required === receipt.bytes + 640));
});

test('refuses ungranted routes, same-name deployment drift, wrong vault and remote workers', async t => {
  const f = fixture(t);
  f.offline.add('first');
  const { grant } = f;
  for (const change of [
    { deployments: [f.permit('first')] },
    { deployments: [{ ...f.permit('second'), descriptorDigest: hash('old deployment') }] },
    { deployments: [{ ...f.permit('second'), baselineDigest: hash('previous report') }] },
    { deployments: [f.permit('external')] },
    { instanceId: 'another project' },
    { sponsorId: 'another sponsor' },
  ]) {
    await assert.rejects(f.run({ grant: { ...grant, ...change } }), { code: 'no-project-route' });
  }
  assert.deepEqual(f.sent(), []);
  assert.deepEqual(f.events.flatMap(event => event.available ? [event.available] : []), ['first']);
});

test('refuses mismatched, missing, ambiguous and conflict sources including an old revision', async t => {
  const f = fixture(t);
  const replacement = { ...f.approved, text: 'Corrected value.', recordId: ref('replacement'),
    previous: f.approved.recordId };
  for (const [items, refs] of [
    [f.items, [{ ...source(f.approved), sourceId: f.work.sourceId }]],
    [f.items.filter(row => row !== f.approved), [source(f.approved)]],
    [[...f.items, f.approved], [source(f.approved)]],
    [[...f.items, replacement], [source(f.approved)]],
    [f.items.map(row => row === f.approved ? replacement : row), [source(f.approved)]],
    [f.items, [source(f.conflict)]],
  ]) {
    await assert.rejects(f.run({ items, grant: { ...f.grant, sources: refs } }),
      { code: 'invalid-project-source' });
  }
  assert.deepEqual(f.events, []);
});

test('requires exact task, purpose, lifetime, bytes and non-duplicate grant entries', async t => {
  const f = fixture(t);
  for (const change of [
    { task: 'draft' }, { purpose: 'general-use' }, { expiresAt: instant },
    { deployments: [{ ...f.permit('first'), modelId: '*' }] },
    { deployments: [f.permit('first'), f.permit('first')] },
    { sources: [source(f.approved), source(f.approved)] },
  ]) {
    await assert.rejects(f.run({ grant: { ...f.grant, ...change } }), { code: 'invalid-project-grant' });
  }
  await assert.rejects(f.run({ task: 'chat' }), { code: 'invalid-project-worker-request' });
  await assert.rejects(f.run({ grant: { ...f.grant, maxBytes: 100 } }), { code: 'project-release-too-large' });
  assert.deepEqual(f.events, []);

  const { receipt } = await f.run();
  await assert.rejects(f.run({ grant: { ...f.grant, maxBytes: receipt.bytes - 1 } }),
    { code: 'project-release-too-large' });
  assert.equal((await f.run({ grant: { ...f.grant, maxBytes: receipt.bytes } })).receipt.bytes, receipt.bytes);
});

test('routing cannot rely on a grant after admission or policy stops supporting it', async t => {
  const f = fixture(t);
  f.evidenceMissing.add('first');
  f.evidenceMissing.add('second');
  await assert.rejects(f.run(), { code: 'no-project-route' });
  f.evidenceMissing.clear();
  f.policy.save({ ...defaultPreferences, automatic: false });
  await assert.rejects(f.run(), { code: 'no-project-route' });
  assert.deepEqual(f.sent(), []);
});

test('withholds a result when the host detects a change during inference', async t => {
  const f = fixture(t);
  let current = true;
  let guards = 0;
  f.outcomes.set('first', () => { current = false; });
  await assert.rejects(f.run({ guard: async () => {
    guards++;
    if (!current) throw new Error(f.approved.text);
  } }), { code: 'changed-project-release', message: 'Project handoff refused' });
  assert.equal(guards, 2);
  assert.deepEqual(f.sent().map(event => event.dispatch), ['first']);
});

test('checks guard, in-place edits and expiry immediately around disclosure', async t => {
  const f = fixture(t);
  await assert.rejects(f.run({ guard: async () => { throw new Error('Project position changed'); } }),
    { code: 'changed-project-release' });
  const previous = f.approved.text;
  await assert.rejects(f.run({ guard: async () => { f.approved.text = 'An in-place edit.'; } }),
    { code: 'changed-project-release' });
  f.approved.text = previous;
  await assert.rejects(f.run({ guard: async () => { f.clock(f.grant.expiresAt); } }),
    { code: 'changed-project-release' });
  assert.deepEqual(f.sent(), []);
});

test('never tries another eligible deployment after uncertain delivery', async t => {
  const f = fixture(t);
  f.outcomes.set('first', () => { throw new Error('Synthetic transport failure'); });
  await assert.rejects(f.run(), { code: 'delivery-uncertain' });
  assert.deepEqual(f.sent().map(event => event.dispatch), ['first']);
  assert.equal(f.policy.summary().history[0].failures, 1);
  assert.equal(f.events.some(event => event.available === 'second'), false);
});

test('withdrawn qualification during delivery withholds the response without fallback', async t => {
  const f = fixture(t);
  f.outcomes.set('first', () => f.evidenceMissing.add('first'));
  await assert.rejects(f.run(), { code: 'delivery-uncertain' });
  assert.deepEqual(f.sent().map(event => event.dispatch), ['first']);
});
