// Tests for user-registered OpenAI-compatible providers (E84-T01).

import { assertPrivate } from './privateFile.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { CustomProviderStore, isLocalUrl } from '../src/customProviders.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function tempStore(t, keychain = null) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-providers-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return new CustomProviderStore({ file: path.join(dir, 'providers.json'), keychain });
}

test('custom providers persist with keys in custody, never in the definition file', async (t) => {
  const keys = [];
  const keychain = { available: () => true, set: async (id, key) => { keys.push({ id, key }); } };
  const store = tempStore(t, keychain);
  const created = await store.add({
    label: 'Groq',
    base_url: 'https://api.groq.com/openai/v1/',
    model: 'my-model-id',
    api_key: 'secret-key-123',
  });
  assert.equal(created.id, 'groq');
  assert.equal(created.kind, 'api');
  assert.equal(created.available, true);
  assert.deepEqual(keys, [{ id: 'groq', key: 'secret-key-123' }]);

  const raw = fs.readFileSync(store.file, 'utf8');
  assert.ok(!raw.includes('secret-key-123'), 'no secret in the definitions file');
  assertPrivate(store.file);

  const reloaded = new CustomProviderStore({ file: store.file });
  assert.equal(reloaded.list().length, 1);
  assert.equal(reloaded.list()[0].has_key, true);
  assert.equal(reloaded.provider('groq').model, 'my-model-id');

  const local = await store.add({ label: 'Ollama', base_url: 'http://localhost:11434/v1', model: 'local-model' });
  assert.equal(local.available, true, 'local endpoints need no key');
  assert.equal(local.local, true);

  store.remove('groq');
  assert.equal(store.list().length, 1);
  assert.equal(store.provider('groq'), undefined);
  await assert.rejects(() => store.add({ label: 'x', base_url: '', model: '' }), /required/);
});

test('custom provider endpoints register, list and delete a provider live', async (t) => {
  const store = tempStore(t);
  const server = createServer({
    providers: [new MockProvider({ id: 'mock', label: 'Mock' })],
    captureClient: null,
    customProviderStore: store,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const created = await (await fetch(`${base}/api/providers/custom`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ label: 'OpenRouter', base_url: 'https://openrouter.ai/api/v1', model: 'free-model', api_key: 'k-123' }),
  })).json();
  assert.equal(created.id, 'openrouter');

  const all = await (await fetch(`${base}/api/providers`)).json();
  assert.ok(all.some((p) => p.id === 'openrouter'), 'new provider is immediately selectable');

  const listed = await (await fetch(`${base}/api/providers/custom`)).json();
  assert.equal(listed.providers.length, 1);
  assert.equal(listed.providers[0].has_key, true);
  assert.ok(!JSON.stringify(listed).includes('k-123'));

  await fetch(`${base}/api/providers/custom/delete`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ id: 'openrouter' }),
  });
  const after = await (await fetch(`${base}/api/providers`)).json();
  assert.ok(!after.some((p) => p.id === 'openrouter'));
});

test('only a loopback host qualifies as a local provider', () => {
  assert.equal(isLocalUrl('http://127.0.0.1:8080/v1'), true);
  assert.equal(isLocalUrl('https://service.example/localhost'), false);
  assert.equal(isLocalUrl('https://localhost.example/'), false);
  assert.equal(isLocalUrl('invalid'), false);
});
