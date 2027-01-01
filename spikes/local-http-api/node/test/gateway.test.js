// Tests for the local gateway provider and its registration script. The
// gateway is scripted and loopback; no real gateway or provider runs here.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { once } from 'node:events';

import { connectGateway } from '../gateway-connect.mjs';
import { CustomProviderStore } from '../src/customProviders.js';
import { GatewayProvider, isGatewayUrl } from '../src/providers/gateway.js';
import { requiresRemotePolicy } from '../src/providerRegistry.js';

// A scripted 9Router stand-in: one combo alias, one canned reply, and a
// record of what it was sent.
async function fakeGateway(t, { alias = 'free-auto', reply = 'scripted reply', catalog, unavailable = false } = {}) {
  const seen = { modelsAuth: [], chats: [] };
  const server = http.createServer(async (req, res) => {
    if (req.method === 'GET' && req.url === '/v1/models') {
      seen.modelsAuth.push(req.headers.authorization ?? null);
      if (unavailable) return res.writeHead(503).end();
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ data: catalog ?? [{ id: alias }, { id: 'heavy-local' }] }));
      return;
    }
    if (req.method === 'POST' && req.url === '/v1/chat/completions') {
      let body = '';
      for await (const chunk of req) body += chunk;
      seen.chats.push({ auth: req.headers.authorization ?? null, body: JSON.parse(body) });
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({
        model: alias,
        choices: [{ message: { role: 'assistant', content: reply } }],
        usage: { prompt_tokens: 3, completion_tokens: 2 },
      }));
      return;
    }
    res.writeHead(404).end();
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  return { url: `http://127.0.0.1:${server.address().port}/v1`, seen };
}

function tempStore(t, keychain = null) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-gateway-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return new CustomProviderStore({ file: path.join(dir, 'providers.json'), keychain });
}

test('the gateway provider chats through its combo alias with the key in the header', async (t) => {
  const gateway = await fakeGateway(t);
  const provider = new GatewayProvider({ baseUrl: gateway.url, apiKey: 'local-gateway-key' });

  const result = await provider.complete('session', 'Say something scripted.');
  assert.equal(result.text, 'scripted reply');
  assert.equal(result.providerId, 'local-gateway');
  assert.equal(gateway.seen.chats.length, 1);
  assert.equal(gateway.seen.chats[0].auth, 'Bearer local-gateway-key');
  assert.equal(gateway.seen.chats[0].body.model, 'free-auto');
  assert.equal(gateway.seen.chats[0].body.stream, false);

  assert.equal(provider.local, false, 'a loopback gateway is still a remote disclosure zone');
  assert.equal(provider.id, 'local-gateway');
});

test('the gateway provider only binds a loopback address', () => {
  assert.equal(isGatewayUrl('http://127.0.0.1:20128/v1'), true);
  assert.equal(isGatewayUrl('http://localhost:20128/v1'), true);
  assert.equal(isGatewayUrl('https://gateway.example.com/v1'), false);
  assert.equal(isGatewayUrl('http://key:secret@127.0.0.1:20128/v1'), false);
  assert.throws(() => new GatewayProvider({ baseUrl: 'http://192.0.2.10/v1' }), TypeError);
  assert.throws(() => new GatewayProvider({ baseUrl: 'https://127.0.0.1.evil.example/v1' }), TypeError);
});

test('a gateway catalog never qualifies for the static-local tariff carve-out', async (t) => {
  const gateway = await fakeGateway(t);
  const provider = new GatewayProvider({ baseUrl: gateway.url, apiKey: '' });
  // The scripted catalog carries no pricing or context. A plain loopback
  // provider would accept a signed tariff here; the gateway must not.
  const limits = { inputRate: 0, outputRate: 0, context: 128000 };
  assert.equal(await provider.available('free-auto', limits), false);
  assert.equal(await provider.available('missing-alias', limits), false);
});

test('connect registers the gateway once, remotely, with the key in custody', async (t) => {
  const gateway = await fakeGateway(t);
  const keys = [];
  const keychain = { available: () => true, set: async (id, key) => { keys.push({ id, key }); }, get: async () => null };
  const store = tempStore(t, keychain);

  const created = await connectGateway({ baseUrl: gateway.url, apiKey: 'local-gateway-key', store });
  assert.equal(created.id, 'local-gateway');
  assert.equal(created.alias, 'free-auto');
  assert.equal(created.combos, 2);
  assert.equal(created.local, false, 'registered as remote even on a loopback address');
  assert.deepEqual(keys, [{ id: 'local-gateway', key: 'local-gateway-key' }]);
  assert.deepEqual(gateway.seen.modelsAuth, ['Bearer local-gateway-key']);

  const raw = fs.readFileSync(store.file, 'utf8');
  assert.ok(!raw.includes('local-gateway-key'), 'no secret in the definitions file');
  assert.equal(store.list().length, 1);
  assert.equal(store.list()[0].local, false);
  assert.equal(store.list()[0].model, 'free-auto');

  const reloaded = new CustomProviderStore({ file: store.file });
  const adapter = reloaded.provider(created.id);
  assert.equal(adapter.local, false);
  assert.equal(requiresRemotePolicy({ inner: adapter, local: true }), true);
  assert.equal(await adapter.available(created.alias, { inputRate: 0, outputRate: 0, context: 4096 }), false);

  const again = await connectGateway({ baseUrl: gateway.url, apiKey: 'local-gateway-key', store });
  assert.equal(again.id, 'local-gateway');
  assert.equal(store.list().length, 1, 're-running replaces the earlier definition');
});

test('connect refuses a missing alias, a remote address and an unavailable gateway', async (t) => {
  const gateway = await fakeGateway(t);
  const store = tempStore(t);
  await assert.rejects(
    () => connectGateway({ baseUrl: gateway.url, alias: 'unknown-combo', apiKey: '', store }),
    /no combo named/,
  );
  await assert.rejects(
    () => connectGateway({ baseUrl: 'https://gateway.example.com/v1', apiKey: '', store }),
    /loopback/,
  );
  const unavailable = await fakeGateway(t, { unavailable: true });
  await assert.rejects(
    () => connectGateway({ baseUrl: unavailable.url, apiKey: '', store }),
    /No gateway answered/,
  );
  await assert.rejects(
    () => connectGateway({ baseUrl: gateway.url, alias: 'auto', apiKey: '', store }),
    /explicit combo alias/,
  );
  assert.equal(store.list().length, 0);
});

test('the known listener stays remote with the flag omitted or cleared', async t => {
  const store = tempStore(t);
  const endpoint = 'http://localhost:20128/v1';
  const saved = await store.add({ label: 'Fixture gateway', base_url: endpoint,
    model: 'fixture-combo', remote: false });
  assert.equal(saved.local, false);
  assert.equal(saved.available, true, 'a local listener can be configured without credentials');
  assert.equal(JSON.parse(fs.readFileSync(store.file, 'utf8'))[0].remote, true);
  assert.equal(requiresRemotePolicy({ baseUrl: 'http://[::1]:20128/api' }), true);
  const ordinary = await store.add({ label: 'Fixture local', base_url: 'http://localhost:18437/v1',
    model: 'fixture-local' });
  assert.equal(ordinary.local, true);
});

test('a marked library can discover models but requires exact quoted availability', async t => {
  const priced = { id: 'fixture-combo', context_length: 4096, pricing: { prompt: '0', completion: '0' } };
  const gateway = await fakeGateway(t, { catalog: [priced, { id: 'unpriced' }] });
  const store = tempStore(t);
  const result = await store.add({ label: 'Fixture library', base_url: gateway.url, library: true, remote: true });
  assert.equal(result.count, 2);
  assert.equal(store.list()[0].local, false);
  const adapter = new CustomProviderStore({ file: store.file }).provider(result.id);
  const limits = { inputRate: 0, outputRate: 0, context: 4096 };
  assert.equal(await adapter.available('fixture-combo', limits), true);
  assert.equal(await adapter.available('fixture-combo', { ...limits, context: 8192 }), false);
  assert.equal(await adapter.available('unpriced', limits), false);
  assert.deepEqual(gateway.seen.chats, []);
});
