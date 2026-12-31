// Tests for OpenRouter PKCE connection and preference-set auto resolution.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { OpenRouterAuth } from '../src/openrouterAuth.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { resolveAutoModel, readPreferences } from '../src/preferences.js';

function tempDir(t, prefix) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

process.env.PNEUMA_PREFERENCES_FILE = path.join(os.tmpdir(), `pneumeral-pref-test-${process.pid}.json`);

test('PKCE connect exchanges the callback code and stores the key in custody', async (t) => {
  const dir = tempDir(t, 'pneumeral-or-test-');
  const keys = [];
  const keychain = { available: () => true, set: async (id, key) => { keys.push({ id, key }); }, get: async () => null };
  const customProviders = new CustomProviderStore({ file: path.join(dir, 'providers.json'), keychain });
  let callbackUrl;
  let exchanged;
  const openExternal = (url) => {
    const u = new URL(url);
    callbackUrl = u.searchParams.get('callback_url');
    assert.equal(u.searchParams.get('code_challenge_method'), 'S256');
    assert.ok(u.searchParams.get('code_challenge').length > 20);
    setImmediate(async () => {
      const cb = new URL(callbackUrl);
      cb.searchParams.set('code', 'test-code');
      await fetch(cb);
    });
  };
  const fetchImpl = async (url, opts = {}) => {
    if (url === 'https://openrouter.ai/api/v1/models') {
      return {
        ok: true,
        json: async () => ({
          data: [
            { id: 'paid-model', pricing: { prompt: '0.00001', completion: '0.00002' } },
            { id: 'free-b', pricing: { prompt: '0', completion: '0' } },
            { id: 'free-a', pricing: { prompt: '0', completion: '0' } },
          ],
        }),
      };
    }
    exchanged = { url, body: JSON.parse(opts.body) };
    return { ok: true, text: async () => JSON.stringify({ key: 'sk-or-test' }), json: async () => ({ key: 'sk-or-test' }) };
  };

  const created = await new OpenRouterAuth({ keychain, customProviders, fetchImpl, openExternal }).connect({ model: 'test-model' });
  assert.equal(created.connected, true);
  assert.equal(created.id, 'openrouter');
  assert.equal(exchanged.url, 'https://openrouter.ai/api/v1/auth/keys');
  assert.equal(exchanged.body.code, 'test-code');
  assert.equal(exchanged.body.code_challenge_method, 'S256');
  assert.ok(exchanged.body.code_verifier.length > 20);
  assert.deepEqual(keys, [{ id: 'openrouter', key: 'sk-or-test' }]);
  assert.equal(customProviders.provider('openrouter').apiKey, 'sk-or-test');
  assert.ok(!fs.readFileSync(path.join(dir, 'providers.json'), 'utf8').includes('sk-or-test'));
  assert.equal(created.preferencesSeeded, 2);
  assert.equal(resolveAutoModel('openrouter', 'auto', process.env.PNEUMA_PREFERENCES_FILE || undefined), 'free-a');
});

test('auto model resolution reads the preference set, with a clear error when absent', async (t) => {
  const dir = tempDir(t, 'pneumeral-pref-test-');
  const file = path.join(dir, 'preferences.json');
  fs.writeFileSync(file, JSON.stringify({ openrouter: ['model-one', 'model-two'] }));
  assert.equal(resolveAutoModel('openrouter', 'auto', file), 'model-one');
  assert.equal(resolveAutoModel('openrouter', 'explicit-model', file), 'explicit-model');
  assert.deepEqual(readPreferences(file), { openrouter: ['model-one', 'model-two'] });
  assert.throws(() => resolveAutoModel('openrouter', 'auto', path.join(dir, 'missing.json')), /No model id or preference set/);
});
