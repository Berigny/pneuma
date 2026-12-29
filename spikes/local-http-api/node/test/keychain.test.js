// Tests for platform key custody and the provider-key endpoint (E73-T04).

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { KeychainStore } from '../src/keychain.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { ClaudeApiProvider } from '../src/providers/claudeApi.js';

test('KeychainStore reads and writes secrets without putting them in process arguments', async () => {
  const calls = [];
  const store = new KeychainStore({
    platform: 'darwin',
    run: async (args, input) => {
      calls.push({ args, input });
      if (args[0] === 'find-generic-password') return { stdout: 'stored-secret\n', stderr: '' };
      return { stdout: '', stderr: '' };
    },
  });
  assert.equal(store.backend, 'keychain');
  assert.equal(store.available(), true);

  assert.equal(await store.get('claude-api'), 'stored-secret');
  const read = calls[0];
  assert.deepEqual(read.args, ['find-generic-password', '-s', 'pneumeral', '-a', 'claude-api', '-w']);
  assert.equal(read.input, undefined);

  await store.set('claude-api', 'new-secret');
  const write = calls[1];
  assert.deepEqual(write.args, ['add-generic-password', '-U', '-s', 'pneumeral', '-a', 'claude-api', '-w']);
  assert.equal(write.input, 'new-secret');
  assert.ok(!write.args.includes('new-secret'), 'secret travels on standard input only');

  await assert.rejects(() => store.set('claude-api', ''), /empty key/);
});

test('KeychainStore reports unsupported platforms without exposing secrets', async () => {
  const store = new KeychainStore({ platform: 'linux', run: async () => { throw new Error('should not run'); } });
  assert.equal(store.backend, 'unsupported');
  assert.equal(store.available(), false);
  assert.equal(await store.get('claude-api'), null);
  await assert.rejects(() => store.set('claude-api', 'x'), /unsupported/);
});

test('provider-key endpoint stores a key in custody, applies it live, and never returns it', async (t) => {
  const saved = [];
  const keychain = {
    backend: 'keychain',
    available: () => true,
    get: async () => null,
    set: async (account, secret) => { saved.push({ account, secret }); return { stored: true }; },
  };
  const provider = new ClaudeApiProvider({ id: 'claude-api', label: 'Claude API', apiKey: '' });
  const server = createServer({
    providers: [provider, new MockProvider({ id: 'mock' })],
    captureClient: null,
    keychain,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await fetch(`${base}/api/provider-key`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ provider: 'claude-api', key: 'test-secret-key' }),
  });
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.deepEqual(body, { provider: 'claude-api', backend: 'keychain', stored: true });
  assert.deepEqual(saved, [{ account: 'claude-api', secret: 'test-secret-key' }]);
  assert.equal(provider.apiKey, 'test-secret-key');

  const status = await (await fetch(`${base}/api/provider-key?provider=claude-api`)).json();
  assert.equal(status.configured, true);
  assert.equal(status.backend, 'keychain');
  assert.ok(!JSON.stringify(status).includes('test-secret-key'));

  const bad = await fetch(`${base}/api/provider-key`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ provider: 'mock', key: 'x' }),
  });
  assert.equal(bad.status, 404);
});

test('provider-key endpoint refuses storage on unsupported platforms', async (t) => {
  const keychain = {
    backend: 'unsupported',
    available: () => false,
    get: async () => null,
    set: async () => { throw new Error('must not be called'); },
  };
  const server = createServer({
    providers: [new ClaudeApiProvider({ id: 'claude-api', apiKey: '' })],
    captureClient: null,
    keychain,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;
  const res = await fetch(`${base}/api/provider-key`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ provider: 'claude-api', key: 'x' }),
  });
  assert.equal(res.status, 501);
});
