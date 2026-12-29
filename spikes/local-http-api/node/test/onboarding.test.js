// Tests for the onboarding API proxy and the first-run wizard UI.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';

import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { ClaudeApiProvider } from '../src/providers/claudeApi.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');

const KEY = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';

function stubOnboardingClient() {
  const state = { completed: false, lock_enabled: false, recovery_acknowledged: false, provider: null };
  return {
    state,
    async get() {
      return {
        vault_dir: '/tmp/pneumeral-test-vault',
        recovery_key: state.recovery_acknowledged ? null : KEY,
        state: { ...state },
      };
    },
    async set(update) {
      Object.assign(state, update);
      return this.get();
    },
  };
}

test('onboarding proxy returns vault state and provider availability', async (t) => {
  const onboardingClient = stubOnboardingClient();
  const server = createServer({
    providers: [
      new MockProvider({ id: 'mock', label: 'Mock' }),
      new ClaudeApiProvider({ id: 'claude-api', label: 'Claude API', apiKey: '' }),
    ],
    captureClient: null,
    onboardingClient,
    publicDir: PUBLIC_DIR,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await fetch(`${base}/api/onboarding`);
  const data = await res.json();
  assert.equal(res.status, 200);
  assert.equal(data.vault_dir, '/tmp/pneumeral-test-vault');
  assert.equal(data.recovery_key, KEY);
  assert.equal(data.state.completed, false);
  const claude = data.providers.find((p) => p.id === 'claude-api');
  const mock = data.providers.find((p) => p.id === 'mock');
  assert.equal(claude.available, false);
  assert.equal(mock.available, true);

  const saved = await (await fetch(`${base}/api/onboarding`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ recovery_acknowledged: true, unexpected: 'ignored' }),
  })).json();
  assert.equal(saved.state.recovery_acknowledged, true);
  assert.equal(saved.recovery_key, null);
  assert.equal(saved.state.unexpected, undefined);
});

test('onboarding proxy reports unavailable without a capture bridge', async (t) => {
  const server = createServer({ providers: [new MockProvider({ id: 'mock' })], captureClient: null, publicDir: PUBLIC_DIR });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;
  const data = await (await fetch(`${base}/api/onboarding`)).json();
  assert.deepEqual(data, { available: false });
});

test('wizard click-through: vault, recovery confirmation, provider, sample prompt', async () => {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const appJs = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const onboardingJs = fs.readFileSync(path.join(PUBLIC_DIR, 'onboarding.js'), 'utf8');
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  const { window } = dom;
  const { document } = window;

  const state = { completed: false, lock_enabled: false, recovery_acknowledged: false, provider: null };
  const updates = [];
  const providers = [
    { id: 'mock', label: 'Mock', kind: 'mock', available: true },
    { id: 'claude-api', label: 'Claude API', kind: 'api', available: true },
  ];
  window.fetch = async (url, opts) => {
    if (url === '/api/providers') return { ok: true, json: async () => providers };
    if (url === '/api/identity') return { ok: true, json: async () => ({ name: 'Mira', purpose: 'Test', personality: 'Calm' }) };
    if (url === '/api/onboarding' && (!opts || opts.method !== 'POST')) {
      return {
        ok: true,
        json: async () => ({
          vault_dir: '/tmp/pneumeral-test-vault',
          recovery_key: state.recovery_acknowledged ? null : KEY,
          state: { ...state },
          providers,
        }),
      };
    }
    if (url === '/api/onboarding' && opts && opts.method === 'POST') {
      const update = JSON.parse(opts.body);
      updates.push(update);
      Object.assign(state, update);
      return {
        ok: true,
        json: async () => ({
          vault_dir: '/tmp/pneumeral-test-vault',
          recovery_key: state.recovery_acknowledged ? null : KEY,
          state: { ...state },
          providers,
        }),
      };
    }
    return { ok: true, json: async () => ({}) };
  };

  window.eval(appJs);
  window.eval(onboardingJs);
  await new Promise((r) => setTimeout(r, 40));

  const dialog = document.getElementById('onboarding');
  assert.ok(dialog, 'wizard dialog exists');
  assert.ok(dialog.open || dialog.hasAttribute('open'), 'wizard opens on first run');
  const content = () => document.getElementById('ob-content');
  assert.ok(content().textContent.includes('A memory that stays'));
  assert.ok(content().textContent.includes('/tmp/pneumeral-test-vault'));

  // Step 1: save lock preference and continue to the recovery key.
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));
  assert.ok(content().textContent.includes('One key.'));
  assert.ok(document.getElementById('ob-key').textContent.replace(/\s+/g, '') === KEY);
  const next = document.getElementById('ob-recovery-next');
  assert.equal(next.disabled, true, 'recovery continue requires confirmation');

  // A wrong confirmation does not enable continuing.
  const confirmInput = document.getElementById('ob-confirm-input');
  confirmInput.value = 'deadbeef';
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  const safe = document.getElementById('ob-safe');
  safe.checked = true;
  safe.dispatchEvent(new window.Event('change', { bubbles: true }));
  assert.equal(next.disabled, true);

  // The real last 8 characters plus the safe-storage checkbox unlock it.
  confirmInput.value = KEY.slice(-8);
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  assert.equal(next.disabled, false);
  next.click();
  await new Promise((r) => setTimeout(r, 20));

  // Step 3: provider choice is applied and saved.
  assert.ok(content().textContent.includes('Choose how'));
  content().querySelector('[data-provider="mock"]').click();
  const providerNext = document.getElementById('ob-provider-next');
  assert.equal(providerNext.disabled, false);
  providerNext.click();
  await new Promise((r) => setTimeout(r, 20));
  assert.deepEqual(updates.map((u) => Object.keys(u)[0]), ['lock_enabled', 'recovery_acknowledged', 'provider']);
  assert.equal(state.provider, 'mock');
  assert.equal(document.getElementById('current-model-title').textContent, 'Mock');

  // Step 4: the sample prompt completes setup and fills the composer.
  assert.ok(content().textContent.includes('Ask, then check'));
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(state.completed, true);
  assert.ok(!dialog.open && !dialog.hasAttribute('open'), 'wizard closes after completion');
  assert.ok(document.getElementById('stage-input').value.startsWith('Who are you'));
  assert.equal(state.recovery_acknowledged, true);
});
