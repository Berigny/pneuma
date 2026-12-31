import assert from 'node:assert/strict';
import { test } from 'node:test';
import { generateKeyPairSync, sign } from 'node:crypto';
import { independentReader, measureWorker } from '../src/liveEvaluation.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { MockProvider } from '../src/providers/mock.js';

const now = () => Date.parse('2026-12-30T12:00:00Z');
const key = () => generateKeyPairSync('ed25519');
function fixture() {
  const sponsor = key();
  const evaluator = key();
  const instanceId = 'did:pneuma:local:' + 'b'.repeat(32);
  const sponsorId = 'ed25519:' + sponsor.publicKey.export({ format: 'jwk' }).x;
  const adapter = new MockProvider({ id: 'trial' });
  const modelId = 'subject';
  const latency = { timeoutMs: 5000 };
  const capabilities = ['text'];
  adapter.descriptor = { revision: 'a'.repeat(64), capabilities, latency, cost: null,
    models: [{ id: modelId, revision: 'b'.repeat(64), capabilities, latency,
      cost: { currency: 'USD', inputMicrosPerMillionTokens: 0, outputMicrosPerMillionTokens: 0 } }] };
  const fields = { instanceId, sponsorId, providerId: adapter.id, modelId,
    descriptorDigest: providerDescriptorDigest(adapter.describe(), modelId),
    baselineId: 'fixture', baselineDigest: 'c'.repeat(64), passedAt: '2026-10-01T00:00:00Z' };
  const admission = { ...fields, signature: sign(null, providerAdmissionBytes(fields), sponsor.privateKey).toString('base64url') };
  const calls = [];
  const host = { answer: () => ({ text: 'HOLD', model: modelId }) };
  adapter.complete = async (session, state) => {
    calls.push({ session, state });
    return host.answer(state);
  };
  const registry = new ProviderRegistry({ instanceId, sponsor: { id: sponsorId, publicKey: sponsor.publicKey },
    providers: [adapter], readAdmission: async () => admission, verifyBaseline: async () => true });
  const trial = { registry, providerId: adapter.id, modelId, task: 'reasoning',
    privateKey: evaluator.privateKey, context: 4096, now };
  return { calls, sponsor, evaluator, admission, host, trial };
}

test('recompute signed observations and refuse altered, missing or stale evidence', async () => {
  const { trial, evaluator, admission, sponsor, calls } = fixture();
  await assert.rejects(measureWorker({ ...trial, privateKey: sponsor.privateKey }));
  await assert.rejects(measureWorker({ ...trial, task: 'capture' }));
  assert.equal(calls.length, 0);
  const { record, report } = await measureWorker(trial);
  assert.equal(calls.length, 6);
  assert.equal(new Set(calls.map(c => c.session)).size, 6);
  assert.equal(report.passed, false);
  assert.equal(report.correct, 2);
  assert.equal(report.correctSilence, 2);
  assert.equal(report.meanGrade, null);
  const { target } = record.data;
  const check = (proof, overrides = {}) => independentReader({
    publicKey: evaluator.publicKey, read: async () => proof, now, ...overrides,
  });
  const verify = check({ ...record, report: { ...report, passed: true } });
  assert.deepEqual(await verify(target, admission), report);
  for (const overrides of [{ providerId: 'other' }, { task: 'chat' }, { modelId: 'other' },
    { baselineDigest: 'd'.repeat(64) }, { descriptorDigest: 'e'.repeat(64) }]) {
    assert.equal(await verify({ ...target, ...overrides }, admission), null);
  }
  for (const fields of [{ instanceId: 'other' }, { sponsorId: 'other' }]) {
    assert.equal(await verify(target, { ...admission, ...fields }), null);
  }
  for (const delta of [-1, 86400000]) {
    assert.equal(await check(record, { now: () => now() + delta })(target, admission), null);
  }
  for (const publicKey of [sponsor.publicKey, key().publicKey]) {
    assert.equal(await check(record, { publicKey })(target, admission), null);
  }
  for (const mutate of [r => { r.data.samples[0].reply = '5'; }, r => r.data.samples.pop(),
    r => { r.data.samples[0] = r.data.samples[1]; }, r => { r.data.context++; },
    r => { r.signature = r.signature.slice(0, -1); }]) {
    const copy = structuredClone(record);
    mutate(copy);
    assert.equal(await check(copy)(target, admission), null);
  }
  assert.equal(await check(null)(target, admission), null);
});

test('each task uses fresh challenges and records transport errors or unconfirmed models as failures', async () => {
  const { trial, host, calls } = fixture();
  host.answer = () => {
    if (calls.length % 2 === 1) throw new Error('untrusted diagnostic');
    return { text: 'discard me', model: 'other' };
  };
  const seeds = new Set();
  for (const task of ['reasoning', 'chat', 'retrieval', 'correction', 'interpretation', 'draft', 'summarise', 'chat']) {
    const { record, report } = await measureWorker({ ...trial, task });
    assert.equal(report.task, task);
    assert.equal(report.cases, 6);
    assert.equal(report.correct, 0);
    assert.equal(report.passed, false);
    assert.ok(record.data.samples.every(s => !s.ok && !s.reply));
    assert.doesNotMatch(JSON.stringify(record), /diagnostic|discard me/);
    seeds.add(record.data.seed);
  }
  assert.equal(seeds.size, 8);
  assert.equal(calls.length, 48);
});
