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

// A scripted 9Router stand-in: one combo alias, one canned reply, and a
// record of what it was sent.
async function fakeGateway(t, { alias = 'free-auto', reply = 'scripted reply' } = {}) {
  const seen = { modelsAuth: [], chats: [] };
  const server = http.createServer(async (req, res) => {
    if (req.method === 'GET' && req.url === '/v1/models') {
      seen.modelsAuth.push(req.headers.authorization ?? null);
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ data: [{ id: alias }, { id: 'heavy-local' }] }));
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
  const provider = new GatewayProvider({ baseUrl: gateway.url });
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

  const again = await connectGateway({ baseUrl: gateway.url, apiKey: 'local-gateway-key', store });
  assert.equal(again.id, 'local-gateway');
  assert.equal(store.list().length, 1, 're-running replaces the earlier definition');
});

test('connect refuses a missing alias, a remote address and a silent gateway', async (t) => {
  const gateway = await fakeGateway(t);
  const store = tempStore(t);
  await assert.rejects(
    () => connectGateway({ baseUrl: gateway.url, alias: 'unknown-combo', store }),
    /no combo named/,
  );
  await assert.rejects(
    () => connectGateway({ baseUrl: 'https://gateway.example.com/v1', store }),
    /loopback/,
  );
  await assert.rejects(
    () => connectGateway({ baseUrl: 'http://127.0.0.1:1/v1', store }),
    /No gateway answered/,
  );
  await assert.rejects(
    () => connectGateway({ baseUrl: gateway.url, alias: 'auto', store }),
    /explicit combo alias/,
  );
  assert.equal(store.list().length, 0);
});
