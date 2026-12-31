// Tests for preference-set auto provider selection when no AutoRouter is configured.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { createServer } from '../src/server.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { MockProvider } from '../src/providers/mock.js';
import { OllamaProvider } from '../src/providers/ollama.js';

test('auto with no keyed providers and no preference file degrades to the offline mock', async (t) => {
  const { base } = await setup(t, { withPreferences: false, withKey: false });
  const res = await fetch(`${base}/api/chat`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'auto-3', model: 'auto', prompt: 'Hello?' }),
  });
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.equal(body.reply, 'Local Ollama reply.');
});

function setup(t, { withPreferences = true, withKey = true } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-auto-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const keychain = { available: () => true, set: async () => {}, get: async () => null };
  const customProviderStore = new CustomProviderStore({ file: path.join(dir, 'providers.json'), keychain });
  const seen = [];
  const openrouter = customProviderStore.provider.bind(customProviderStore);
  return (async () => {
    await customProviderStore.add({ label: 'OpenRouter', base_url: 'https://openrouter.ai/api/v1', model: 'auto', api_key: withKey ? 'sk-or-test' : '' });
    const provider = openrouter('openrouter');
    provider.complete = async (_s, input) => {
      seen.push(input);
      return { text: 'Reply from OpenRouter.', providerId: 'openrouter' };
    };
    const preferencesFile = path.join(dir, 'preferences.json');
    if (withPreferences) fs.writeFileSync(preferencesFile, JSON.stringify({ openrouter: ['model-one', 'model-two'] }));
    process.env.PNEUMA_PREFERENCES_FILE = preferencesFile;
    t.after(() => { delete process.env.PNEUMA_PREFERENCES_FILE; });
    const recorded = [];
    const captureClient = {
      async recordTurn(req) {
        recorded.push(req);
        return { written: 'new', prompt_id: 'sha256:p1', reply_id: 'sha256:r1', reply_grade: { grade: 'thin', score: '60' } };
      },
      async endSession() { return {}; },
    };
    const ollama = new OllamaProvider({ id: 'ollama', label: 'Ollama local' });
    ollama.complete = async () => ({ text: 'Local Ollama reply.', providerId: 'ollama' });
    const server = createServer({
      providers: [new MockProvider({ id: 'mock', label: 'Mock', responses: [{ text: 'Offline reply.' }] }), ollama],
      captureClient,
      recallClient: { recall: async () => ({ records: [] }) },
      customProviderStore,
    });
    await new Promise((r) => server.listen(0, '127.0.0.1', r));
    t.after(() => server.close());
    const base = `http://127.0.0.1:${server.address().port}`;
    return { base, seen, recorded, provider: openrouter('openrouter') };
  })();
}

test('auto selects the preferred provider and model when no AutoRouter is configured', async (t) => {
  const { base, seen, recorded } = await setup(t);
  const res = await fetch(`${base}/api/chat`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'auto-1', model: 'auto', prompt: 'Hello?' }),
  });
  assert.equal(res.status, 200, 'auto must not fail with the automatic-router error');
  const body = await res.json();
  assert.equal(body.reply, 'Reply from OpenRouter.');
  assert.equal(seen.length, 1);
  assert.equal(seen[0].userPrompt, 'Hello?');
  assert.equal(recorded[0].model, 'openrouter');
});

test('auto without a preference file uses a keyed provider when available', async (t) => {
  const { base, recorded } = await setup(t, { withPreferences: false });
  const res = await fetch(`${base}/api/chat`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'auto-2', model: 'auto', prompt: 'Hello?' }),
  });
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.equal(body.reply, 'Reply from OpenRouter.');
  assert.equal(recorded[0].model, 'openrouter');
});

test('auto falls back to local Ollama when the preferred provider is rate limited', async (t) => {
  const { base, recorded, provider } = await setup(t);
  provider.complete = async () => { throw new Error('Provider unavailable (429)'); };
  const res = await fetch(`${base}/api/chat`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'auto-4', model: 'auto', prompt: 'Hello?' }),
  });
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.equal(body.reply, 'Local Ollama reply.');
  assert.equal(recorded[0].model, 'ollama');
});
