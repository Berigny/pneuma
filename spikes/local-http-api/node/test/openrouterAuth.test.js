// Tests for provider setup, candidate nominations and exact model dispatch.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { generateKeyPairSync, sign } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { OpenRouterAuth } from '../src/openrouterAuth.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { readPreferences } from '../src/preferences.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';
import { OpenAiApiProvider, discover } from '../src/providers/openaiApi.js';

function settings(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-pref-test-'));
  const previous = process.env.PNEUMA_PREFERENCES_FILE;
  const file = path.join(dir, 'preferences.json');
  process.env.PNEUMA_PREFERENCES_FILE = file;
  t.after(() => {
    if (previous === undefined) delete process.env.PNEUMA_PREFERENCES_FILE;
    else process.env.PNEUMA_PREFERENCES_FILE = previous;
    fs.rmSync(dir, { recursive: true, force: true });
  });
  return { dir, file };
}

test('PKCE keeps an explicit model, stores the key in custody and seeds candidate nominations', async t => {
  const { dir } = settings(t);
  const keys = [];
  const keychain = { available: () => true, set: async (id, key) => { keys.push({ id, key }); }, get: async () => null };
  const customProviders = new CustomProviderStore({ file: path.join(dir, 'providers.json'), keychain });
  let exchanged;
  const openExternal = url => {
    const auth = new URL(url);
    assert.equal(auth.searchParams.get('code_challenge_method'), 'S256');
    assert.ok(auth.searchParams.get('code_challenge').length > 20);
    const callback = new URL(auth.searchParams.get('callback_url'));
    callback.searchParams.set('code', 'test-code');
    return fetch(callback);
  };
  const fetchImpl = async (url, opts = {}) => {
    if (url.endsWith('/models')) {
      assert.equal(opts.redirect, 'error');
      return Response.json({ data: [
        { id: 'paid', pricing: { prompt: '0.00001', completion: '0.00002' } },
        { id: 'free-b', pricing: { prompt: '0', completion: '0' } },
        { id: 'free-a', pricing: { prompt: '0.0000', completion: '0' } },
        { id: 'missing' },
        { id: 'nulls', pricing: { prompt: null, completion: null } },
        { id: 'empty', pricing: { prompt: '', completion: ' ' } },
        { id: 'booleans', pricing: { prompt: false, completion: false } },
        { id: 'numeric', pricing: { prompt: 0, completion: 0 } },
        { id: 'malformed', pricing: { prompt: '0e0', completion: '0x0' } },
        { id: 'partial', pricing: { prompt: '0' } },
      ] });
    }
    exchanged = { url, body: JSON.parse(opts.body) };
    return Response.json({ key: 'fixture-key' });
  };

  const created = await new OpenRouterAuth({ keychain, customProviders, fetchImpl, openExternal }).connect({ model: 'chosen-model' });
  assert.equal(created.connected, true);
  assert.equal(created.id, 'openrouter');
  assert.equal(exchanged.url, 'https://openrouter.ai/api/v1/auth/keys');
  assert.equal(exchanged.body.code, 'test-code');
  assert.equal(exchanged.body.code_challenge_method, 'S256');
  assert.ok(exchanged.body.code_verifier.length > 20);
  assert.deepEqual(keys, [{ id: 'openrouter', key: 'fixture-key' }]);
  assert.equal(customProviders.provider('openrouter').model, 'chosen-model');
  assert.ok(!fs.readFileSync(path.join(dir, 'providers.json'), 'utf8').includes('fixture-key'));
  assert.equal(created.preferencesSeeded, 2);
  assert.deepEqual(readPreferences(), { openrouter: ['free-a', 'free-b'] });
});

test('candidate seeding leaves an existing preference file alone', async t => {
  const { file } = settings(t);
  const previous = { openrouter: ['manual-candidate'] };
  fs.writeFileSync(file, JSON.stringify(previous));
  let calls = 0;
  const auth = new OpenRouterAuth({ fetchImpl: async () => { calls++; } });
  assert.equal(await auth.seedPreferences('fixture-key'), 0);
  assert.equal(calls, 0);
  assert.deepEqual(readPreferences(), previous);
});

test('saved favourites cannot supply or replace a manual or signed model id', async t => {
  const { file } = settings(t);
  fs.writeFileSync(file, JSON.stringify({ fixture: ['unreviewed-model'] }));
  const sent = [];
  t.mock.method(globalThis, 'fetch', async (_url, opts) => {
    const { model } = JSON.parse(opts.body);
    sent.push(model);
    return Response.json({ model, choices: [{ message: { content: 'Synthetic reply.' } }] });
  });
  const adapter = new OpenAiApiProvider({ id: 'fixture', baseUrl: 'http://127.0.0.1:9999', model: 'auto', apiKey: '' });
  await assert.rejects(adapter.complete('test-session', 'Synthetic question.'), /Configure an explicit model/);
  assert.deepEqual(sent, []);
  adapter.model = 'chosen-model';
  assert.equal((await adapter.complete('test-session', 'Synthetic question.')).model, 'chosen-model');

  const modelId = 'signed-model';
  const revision = '1'.repeat(64);
  const metadata = { revision, capabilities: ['text'], cost: null, latency: { timeoutMs: 1000 } };
  adapter.descriptor = { ...metadata, models: [{ id: modelId, ...metadata }] };
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const sponsorId = 'ed25519:' + publicKey.export({ format: 'jwk' }).x;
  const fields = {
    instanceId: 'did:pneuma:local:' + '1'.repeat(32), sponsorId, providerId: 'fixture', modelId,
    descriptorDigest: providerDescriptorDigest(adapter.describe(), modelId),
    baselineId: 'test-baseline', baselineDigest: '2'.repeat(64), passedAt: '2026-12-31T00:00:00Z',
  };
  const admission = { ...fields, signature: sign(null, providerAdmissionBytes(fields), privateKey).toString('base64url') };
  const registry = new ProviderRegistry({
    providers: [adapter], instanceId: fields.instanceId, sponsor: { id: sponsorId, publicKey },
    readAdmission: async () => admission, verifyBaseline: async record => record.baselineDigest === fields.baselineDigest,
  });
  const worker = await registry.resolve('fixture', modelId);
  assert.equal((await worker.complete('test-session', { userPrompt: 'Synthetic question.', modelName: 'auto' })).model, modelId);
  assert.deepEqual(sent, ['chosen-model', modelId]);
});

test('catalog availability requires a known tariff, with an omitted local catalog tariff checked against signed rates', async t => {
  let row = { id: 'candidate', context_length: 4096 };
  t.mock.method(globalThis, 'fetch', async () => Response.json({ data: [row] }));
  const remote = new OpenAiApiProvider({ baseUrl: 'https://fixture.invalid/v1', apiKey: '' });
  const local = new OpenAiApiProvider({ baseUrl: 'http://127.0.0.1:9999', apiKey: '' });
  const limits = { inputRate: 0, outputRate: 0, context: 4096 };
  assert.equal(await remote.available('candidate', limits), false);
  assert.equal(await local.available('candidate', limits), true);
  assert.equal(await local.available('candidate', { ...limits, inputRate: null }), false);
  for (const pricing of [null, {}, { prompt: '0', completion: null }, { prompt: '0x0', completion: '0' }]) {
    row = { ...row, pricing };
    assert.equal(await remote.available('candidate', limits), false);
    assert.equal(await local.available('candidate', limits), false);
  }
  row = { ...row, pricing: { prompt: '0', completion: '0.00' } };
  assert.equal(await remote.available('candidate', limits), true);
});

test('discovery skips alias id shapes it cannot address but keeps the rest', async () => {
  const fetchImpl = async () => Response.json({ data: [
    { id: '~vendor/shortcut-latest', context_length: 4096, pricing: { prompt: '0', completion: '0' } },
    { id: 'vendor/usable-model:free', context_length: 8192, pricing: { prompt: '0', completion: '0' } },
    { id: 'vendor/usable-model:free' },
  ] });
  // The duplicate usable id is ambiguous and still refuses the catalog.
  await assert.rejects(() => discover({ baseUrl: 'https://provider.example/v1', apiKey: '' }, fetchImpl), /Ambiguous/);
  const rows = await discover({ baseUrl: 'https://provider.example/v1', apiKey: '' }, async () => Response.json({ data: [
    { id: '~vendor/shortcut-latest', context_length: 4096, pricing: { prompt: '0', completion: '0' } },
    { id: 'vendor/usable-model:free', context_length: 8192, pricing: { prompt: '0', completion: '0' } },
  ] }));
  assert.deepEqual(rows.map(r => r.id), ['vendor/usable-model:free']);
  assert.equal(rows[0].context, 8192);
});

test('connecting without a model registers a library, preserving nominations across a restart', async t => {
  const { dir } = settings(t);
  const file = path.join(dir, 'providers.json');
  let discoveries = 0;
  const fetchImpl = async (url, opts) => {
    if (url.endsWith('/models')) {
      discoveries++;
      assert.equal(opts.redirect, 'error');
      return Response.json({ data: [{ id: 'free', context_length: 4096,
        pricing: { prompt: '0', completion: '0' } }] });
    }
    assert.equal(opts.redirect, 'error');
    return Response.json({ key: 'fixture-key' });
  };
  const store = new CustomProviderStore({ file, fetchImpl });
  const openExternal = url => {
    const callback = new URL(new URL(url).searchParams.get('callback_url'));
    callback.searchParams.set('code', 'fixture-code');
    return fetch(callback);
  };
  const created = await new OpenRouterAuth({ customProviders: store, fetchImpl, openExternal }).connect();
  assert.equal(created.library, true);
  assert.equal(created.count, 1);
  assert.equal(created.preferencesSeeded, 1);
  assert.deepEqual(readPreferences(), { [created.id]: ['free'] });
  assert.equal(discoveries, 1);
  const reopened = new CustomProviderStore({ file, fetchImpl });
  assert.equal(reopened.list()[0].library, true);
  assert.equal(reopened.list()[0].model, '');
  const { publicKey } = generateKeyPairSync('ed25519');
  const candidates = [];
  const registry = await reopened.registry({
    instanceId: 'synthetic', sponsor: { id: 'ed25519:' + publicKey.export({ format: 'jwk' }).x, publicKey },
    evaluate: async row => { candidates.push(row); return null; },
    verifyBaseline: async () => false, readAdmission: async () => null,
  });
  assert.deepEqual(candidates.map(row => [row.id, row.nominated]), [['free', true]]);
  assert.deepEqual(registry.list(), []);
});

test('old placeholder connections become inventory only and retain their original id', t => {
  const { dir } = settings(t);
  const file = path.join(dir, 'providers.json');
  fs.writeFileSync(file, JSON.stringify([{ id: 'former', base_url: 'https://example.invalid/v1',
    label: 'Legacy', model: 'auto', has_key: false }]));
  const [entry] = new CustomProviderStore({ file }).list();
  assert.equal(entry.id, 'former');
  assert.equal(entry.library, true);
  assert.equal(entry.model, '');
});
