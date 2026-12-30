// Tests for the onboarding API proxy and the first-run wizard UI.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import fs from 'node:fs';
import { createServer as createHttpServer } from 'node:http';
import path from 'node:path';
import { setImmediate as settle } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';

import { OnboardingClient } from '../src/onboardingClient.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { ClaudeApiProvider } from '../src/providers/claudeApi.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');

const KEY = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';

function stubOnboardingClient(saved = {}) {
  const state = {
    completed: false,
    lock_enabled: false,
    recovery_acknowledged: false,
    provider: null,
    ...saved,
  };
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

async function listenOnLoopback(t, server) {
  await once(server.listen(0, '127.0.0.1'), 'listening');
  t.after(() => new Promise(resolve => server.close(resolve)));
  return `http://127.0.0.1:${server.address().port}`;
}

function wizardWindow(t) {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  t.after(() => dom.window.close());
  return dom.window;
}

async function loadWizard(window) {
  window.eval(fs.readFileSync(path.join(PUBLIC_DIR, 'onboarding.js'), 'utf8'));
  await settle();
}

function assertRecoveryHidden(document) {
  assert.equal(document.getElementById('ob-key'), null);
  assert.equal(document.getElementById('ob-confirm-input'), null);
  const content = document.getElementById('ob-content').textContent;
  assert.ok(!content.replace(/\s/g, '').includes(KEY), 'the recovery key is absent from wizard text');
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
  const base = await listenOnLoopback(t, server);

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

  const reread = await fetch(`${base}/api/onboarding`);
  assert.equal(reread.status, 200);
  const after = await reread.json();
  assert.equal(after.recovery_key, null);
  assert.deepEqual(after.state, saved.state);
});

test('onboarding proxy reports unavailable without a capture bridge', async (t) => {
  const server = createServer({ providers: [new MockProvider({ id: 'mock' })], captureClient: null, publicDir: PUBLIC_DIR });
  const base = await listenOnLoopback(t, server);
  const data = await (await fetch(`${base}/api/onboarding`)).json();
  assert.deepEqual(data, { available: false });
});

test('onboarding proxy surfaces a bridge refusal for unreadable state', async (t) => {
  const requests = [];
  const bridge = createHttpServer((req, res) => {
    requests.push([req.method, req.url]);
    req.resume();
    res.writeHead(422, { 'content-type': 'application/json' });
    res.end(JSON.stringify({ error: 'onboarding state unreadable' }));
  });
  const bridgeUrl = await listenOnLoopback(t, bridge);
  const base = await listenOnLoopback(t, createServer({
    providers: [new MockProvider({ id: 'mock' })],
    onboardingClient: new OnboardingClient(bridgeUrl),
    publicDir: PUBLIC_DIR,
  }));
  const url = `${base}/api/onboarding`;
  const get = await fetch(url);
  assert.equal(get.status, 500);
  assert.deepEqual(await get.json(), { error: 'onboarding fetch failed (422)' });

  const post = await fetch(url, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ lock_enabled: true }),
  });
  assert.equal(post.status, 500);
  const error = await post.json();
  assert.deepEqual(Object.keys(error), ['error']);
  assert.match(error.error, /^onboarding save failed \(422\).*onboarding state unreadable/);
  assert.deepEqual(requests, [['GET', '/onboarding'], ['POST', '/onboarding']]);
});

test('wizard click-through: vault, recovery confirmation, provider, sample prompt', async (t) => {
  const appJs = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const window = wizardWindow(t);
  const { document } = window;

  const state = { completed: false, lock_enabled: false, recovery_acknowledged: false, provider: null };
  const updates = [];
  const providers = [
    { id: 'mock', label: 'Mock', kind: 'mock', available: true },
    { id: 'claude-api', label: 'Claude API', kind: 'api', available: true },
  ];
  window.fetch = async (url, opts) => {
    if (url === '/api/providers') return { ok: true, json: async () => providers };
    if (url === '/api/clients') {
      return {
        ok: true,
        json: async () => ({
          chat: { state: 'healthy' },
          bridge: { state: 'healthy' },
          clients: [{ id: 'claude-code', label: 'Claude Code', detected: true, state: 'detected', version: '1.0', note: 'Plugin' }],
        }),
      };
    }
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
  await loadWizard(window);

  const dialog = document.getElementById('onboarding');
  assert.ok(dialog, 'wizard dialog exists');
  assert.ok(dialog.open || dialog.hasAttribute('open'), 'wizard opens on first run');
  const content = () => document.getElementById('ob-content');
  assert.ok(content().textContent.includes('A memory that stays'));
  assert.ok(content().textContent.includes('/tmp/pneumeral-test-vault'));

  const lock = document.getElementById('ob-lock');
  assert.equal(lock.checked, false, 'device lock is optional');
  lock.click();

  // Save the lock preference and continue to the recovery key.
  content().querySelector('.ob-primary').click();
  await settle();
  assert.deepEqual(updates, [{ lock_enabled: true }]);
  assert.ok(content().textContent.includes('One key.'));
  assert.ok(document.getElementById('ob-key').textContent.replace(/\s+/g, '') === KEY);
  const next = document.getElementById('ob-recovery-next');
  assert.equal(next.disabled, true, 'recovery continue requires confirmation');

  // A wrong confirmation does not enable continuing.
  const confirmInput = document.getElementById('ob-confirm-input');
  confirmInput.value = 'deadbeef';
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  const safe = document.getElementById('ob-safe');
  safe.click();
  assert.equal(next.disabled, true);
  next.click();
  assert.equal(updates.length, 1, 'a wrong suffix sends no acknowledgment');

  safe.click();
  confirmInput.value = KEY.slice(-8);
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  assert.equal(next.disabled, true, 'a correct suffix still requires safe-storage confirmation');
  next.click();
  assert.equal(updates.length, 1, 'an unchecked confirmation sends no acknowledgment');

  safe.click();
  assert.equal(next.disabled, false);
  next.click();
  await settle();
  assert.deepEqual(updates[1], { recovery_acknowledged: true });
  assertRecoveryHidden(document);

  document.getElementById('ob-back').click();
  assert.equal(document.getElementById('ob-step-count').textContent, '02 / 05');
  assertRecoveryHidden(document);
  content().querySelector('.ob-primary').click();
  await settle();
  assert.equal(updates.length, 2, 'revisiting recovery sends no additional acknowledgment');

  // Step 3: the connection step shows the live health report.
  assert.ok(content().textContent.includes('Everything talks'));
  assert.ok(content().textContent.includes('Claude Code'));
  assert.ok(content().textContent.includes('Healthy'));
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));

  // Step 4: provider choice is applied and saved.
  assert.ok(content().textContent.includes('Choose how'));
  content().querySelector('[data-provider="mock"]').click();
  const providerNext = document.getElementById('ob-provider-next');
  assert.equal(providerNext.disabled, false);
  providerNext.click();
  await new Promise((r) => setTimeout(r, 20));
  assert.deepEqual(updates.map((u) => Object.keys(u)[0]), ['lock_enabled', 'recovery_acknowledged', 'provider']);
  assert.equal(state.provider, 'mock');
  assert.equal(document.getElementById('current-model-title').textContent, 'Mock');

  // Step 5: the sample prompt completes setup and fills the composer.
  assert.ok(content().textContent.includes('Ask, then check'));
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(state.completed, true);
  assert.ok(!dialog.open && !dialog.hasAttribute('open'), 'wizard closes after completion');
  assert.ok(document.getElementById('stage-input').value.startsWith('Who are you'));
  assert.equal(state.recovery_acknowledged, true);
});

test('wizard resumes with saved lock and provider and leaves recovery hidden', async (t) => {
  const onboarding = stubOnboardingClient({
    lock_enabled: true, recovery_acknowledged: true, provider: 'reserve',
  });
  const providers = [
    { id: 'mock', label: 'Mock', kind: 'mock', available: true },
    { id: 'reserve', label: 'Reserve', kind: 'mock', available: true },
  ];
  const updates = [];
  const window = wizardWindow(t);
  const { document } = window;
  window.fetch = async (url, options) => {
    if (url === '/api/clients') return Response.json({ clients: [] });
    assert.equal(url, '/api/onboarding');
    if (options.method === 'POST') {
      const update = JSON.parse(options.body);
      updates.push(update);
      return Response.json(await onboarding.set(update));
    }
    return Response.json({ ...await onboarding.get(), providers });
  };
  await loadWizard(window);

  assert.equal(document.getElementById('onboarding').open, true);
  assert.ok(document.querySelector('.ob-path').textContent.includes('/tmp/pneumeral-test-vault'));
  assert.equal(document.getElementById('ob-lock').checked, true);
  assert.deepEqual(updates, []);

  const continueStep = () => document.querySelector('#ob-content .ob-primary').click();
  continueStep();
  await settle();
  assert.equal(document.getElementById('ob-step-count').textContent, '02 / 05');
  assertRecoveryHidden(document);
  continueStep();
  continueStep();
  assert.equal(document.querySelector('.ob-provider.selected').dataset.provider, 'reserve');
  assert.deepEqual(updates, [{ lock_enabled: true }]);

  document.getElementById('ob-later').click();
  document.getElementById('onboarding-open').click();
  await settle();
  assert.equal(document.getElementById('onboarding').open, true);
  continueStep();
  await settle();
  assertRecoveryHidden(document);
  assert.deepEqual(updates, [{ lock_enabled: true }, { lock_enabled: true }]);

  await onboarding.set({ completed: true });
  const reopened = wizardWindow(t);
  reopened.fetch = window.fetch;
  await loadWizard(reopened);
  assert.equal(reopened.document.getElementById('onboarding').open, false);
  assertRecoveryHidden(reopened.document);
  assert.equal(updates.length, 2, 'completed setup performs no wizard updates on reload');
});

test('wizard stays closed when onboarding state cannot be read', async (t) => {
  for (const [name, status, body] of [
    ['bridge refusal', 500, '{"error":"onboarding fetch failed (422)"}'],
    ['malformed JSON', 200, '{"state":'],
    ['missing state', 200, JSON.stringify({ state: null, recovery_key: KEY })],
  ]) {
    await t.test(name, async (t) => {
      const window = wizardWindow(t);
      const { document } = window;
      const requests = [];
      window.fetch = async (url, options) => {
        requests.push([url, options.method ?? 'GET']);
        return new Response(body, { status });
      };
      await loadWizard(window);
      assert.equal(document.getElementById('onboarding').open, false);
      document.getElementById('onboarding-open').click();
      await settle();
      assert.equal(document.getElementById('onboarding').open, false);
      assertRecoveryHidden(document);
      assert.deepEqual(requests, [['/api/onboarding', 'GET'], ['/api/onboarding', 'GET']]);
    });
  }
});

test('wizard key entry stores an unavailable provider key in Keychain and enables it', async () => {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const appJs = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const onboardingJs = fs.readFileSync(path.join(PUBLIC_DIR, 'onboarding.js'), 'utf8');
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  const { window } = dom;
  const { document } = window;

  const state = { completed: false, lock_enabled: false, recovery_acknowledged: false, provider: null };
  let claudeAvailable = false;
  const keyPosts = [];
  window.fetch = async (url, opts) => {
    const providers = [
      { id: 'mock', label: 'Mock', kind: 'mock', available: true },
      { id: 'claude-api', label: 'Claude API', kind: 'api', available: claudeAvailable },
    ];
    if (url === '/api/providers') return { ok: true, json: async () => providers };
    if (url === '/api/identity') return { ok: true, json: async () => ({ name: 'Mira' }) };
    if (url === '/api/clients') return { ok: true, json: async () => ({ chat: { state: 'healthy' }, bridge: { state: 'healthy' }, clients: [] }) };
    if (url.startsWith('/api/provider-key?')) {
      return { ok: true, json: async () => ({ provider: 'claude-api', backend: 'keychain', configured: claudeAvailable, stored_in_keychain: claudeAvailable }) };
    }
    if (url === '/api/provider-key' && opts && opts.method === 'POST') {
      keyPosts.push(JSON.parse(opts.body));
      claudeAvailable = true;
      return { ok: true, json: async () => ({ provider: 'claude-api', backend: 'keychain', stored: true }) };
    }
    if (url === '/api/onboarding' && (!opts || opts.method !== 'POST')) {
      return {
        ok: true,
        json: async () => ({
          vault_dir: '/tmp/vault',
          recovery_key: state.recovery_acknowledged ? null : KEY,
          state: { ...state },
          providers,
        }),
      };
    }
    if (url === '/api/onboarding' && opts && opts.method === 'POST') {
      Object.assign(state, JSON.parse(opts.body));
      return { ok: true, json: async () => ({ vault_dir: '/tmp/vault', recovery_key: state.recovery_acknowledged ? null : KEY, state: { ...state }, providers: [] }) };
    }
    return { ok: true, json: async () => ({}) };
  };

  window.eval(appJs);
  window.eval(onboardingJs);
  await new Promise((r) => setTimeout(r, 40));

  const content = () => document.getElementById('ob-content');
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));
  const confirmInput = document.getElementById('ob-confirm-input');
  confirmInput.value = KEY.slice(-8);
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  const safe = document.getElementById('ob-safe');
  safe.checked = true;
  safe.dispatchEvent(new window.Event('change', { bubbles: true }));
  document.getElementById('ob-recovery-next').click();
  await new Promise((r) => setTimeout(r, 30));
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));

  // The unavailable API provider offers key entry instead of selection.
  content().querySelector('[data-provider="claude-api"]').click();
  await new Promise((r) => setTimeout(r, 30));
  const keyInput = document.getElementById('ob-api-key');
  assert.ok(keyInput, 'key form appears');
  keyInput.value = 'wizard-secret';
  const form = content().querySelector('.ob-key-form');
  form.dispatchEvent(new window.Event('submit', { bubbles: true, cancelable: true }));
  await new Promise((r) => setTimeout(r, 40));

  assert.deepEqual(keyPosts, [{ provider: 'claude-api', key: 'wizard-secret' }]);
  assert.ok(!content().textContent.includes('wizard-secret'), 'secret is never shown after saving');
  const next = document.getElementById('ob-provider-next');
  assert.equal(next.disabled, false, 'provider becomes selectable after storage');
  next.click();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(state.provider, 'claude-api');
});

test('wizard connect CTA connects a browser provider and shows the persistent session', async () => {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const appJs = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const onboardingJs = fs.readFileSync(path.join(PUBLIC_DIR, 'onboarding.js'), 'utf8');
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  const { window } = dom;
  const { document } = window;

  const state = { completed: false, lock_enabled: false, recovery_acknowledged: false, provider: null };
  let duckConnected = false;
  const connectPosts = [];
  window.fetch = async (url, opts) => {
    const providers = [
      { id: 'mock', label: 'Mock', kind: 'mock', available: true },
      { id: 'duck-ai', label: 'Duck.ai', kind: 'playwright', available: true, connected: duckConnected },
    ];
    if (url === '/api/providers') return { ok: true, json: async () => providers };
    if (url === '/api/identity') return { ok: true, json: async () => ({ name: 'Mira' }) };
    if (url === '/api/clients') return { ok: true, json: async () => ({ chat: { state: 'healthy' }, bridge: { state: 'healthy' }, clients: [] }) };
    if (url === '/api/connect' && opts && opts.method === 'POST') {
      connectPosts.push(JSON.parse(opts.body));
      duckConnected = true;
      return { ok: true, json: async () => ({ id: 'duck-ai', connected: true }) };
    }
    if (url === '/api/onboarding' && (!opts || opts.method !== 'POST')) {
      return { ok: true, json: async () => ({ vault_dir: '/tmp/vault', recovery_key: state.recovery_acknowledged ? null : KEY, state: { ...state }, providers }) };
    }
    if (url === '/api/onboarding' && opts && opts.method === 'POST') {
      Object.assign(state, JSON.parse(opts.body));
      return { ok: true, json: async () => ({ vault_dir: '/tmp/vault', recovery_key: state.recovery_acknowledged ? null : KEY, state: { ...state }, providers }) };
    }
    return { ok: true, json: async () => ({}) };
  };

  window.eval(appJs);
  window.eval(onboardingJs);
  await new Promise((r) => setTimeout(r, 40));

  const content = () => document.getElementById('ob-content');
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));
  const confirmInput = document.getElementById('ob-confirm-input');
  confirmInput.value = KEY.slice(-8);
  confirmInput.dispatchEvent(new window.Event('input', { bubbles: true }));
  const safe = document.getElementById('ob-safe');
  safe.checked = true;
  safe.dispatchEvent(new window.Event('change', { bubbles: true }));
  document.getElementById('ob-recovery-next').click();
  await new Promise((r) => setTimeout(r, 30));
  content().querySelector('.ob-primary').click();
  await new Promise((r) => setTimeout(r, 20));

  content().querySelector('[data-provider="duck-ai"]').click();
  await new Promise((r) => setTimeout(r, 20));
  const connectBtn = document.getElementById('ob-connect');
  assert.ok(connectBtn, 'one-click connect CTA appears');
  assert.ok(connectBtn.textContent.includes('Connect Duck.ai'));
  connectBtn.click();
  await new Promise((r) => setTimeout(r, 40));

  assert.deepEqual(connectPosts, [{ provider: 'duck-ai' }]);
  assert.ok(content().textContent.includes('Connected. The signed-in profile stays on this machine.'));
  const next = document.getElementById('ob-provider-next');
  assert.equal(next.disabled, false);
  next.click();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(state.provider, 'duck-ai');
});
