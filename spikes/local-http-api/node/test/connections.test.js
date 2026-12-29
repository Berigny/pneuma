// Tests for one-click browser provider connections (E73-T04).

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { BrowserConnections } from '../src/connections.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function fakeBrowser() {
  const calls = { launched: [], pages: [] };
  const launch = async (profileDir, { headless }) => {
    calls.launched.push({ profileDir, headless });
    return {
      newPage: async () => {
        const page = {
          goto: async (url) => { calls.pages.push(url); },
          locator: () => ({ first: () => ({ waitFor: async () => {} }) }),
        };
        return page;
      },
      close: async () => { calls.closed = true; },
    };
  };
  return { calls, launch };
}

test('connect marks a provider connected in its own persistent profile', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-conn-test-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const { calls, launch } = fakeBrowser();
  const connections = new BrowserConnections({ root, launch, now: () => new Date('2026-12-30T00:00:00Z') });

  assert.equal(connections.isConnected('duck-ai'), false);
  assert.deepEqual(connections.status().map((c) => [c.id, c.connected]), [
    ['duck-ai', false],
    ['google-search-ai', false],
  ]);

  const result = await connections.connect('duck-ai');
  assert.deepEqual(result, { id: 'duck-ai', connected: true });
  assert.equal(connections.isConnected('duck-ai'), true);
  assert.equal(connections.isConnected('google-search-ai'), false);
  assert.equal(calls.launched[0].profileDir, path.join(root, 'duck-ai'));
  assert.equal(calls.launched[0].headless, false, 'connect opens a visible browser for sign-in');
  assert.deepEqual(calls.pages, ['https://duck.ai/chat?ia=chat']);
  assert.equal(calls.closed, true, 'the connection window is closed after readiness');
  const marker = JSON.parse(fs.readFileSync(path.join(root, 'duck-ai', 'pneumeral-connection.json'), 'utf8'));
  assert.equal(marker.connected, true);

  await assert.rejects(() => connections.connect('mock'), /does not support browser connection/);
});

test('connection endpoints report status and run connect', async (t) => {
  const calls = [];
  const connections = {
    status: () => [{ id: 'duck-ai', connected: false, profile: '/tmp/profile' }],
    isConnected: () => false,
    connect: async (id, opts) => { calls.push({ id, opts }); return { id, connected: true }; },
  };
  const server = createServer({
    providers: [new MockProvider({ id: 'mock' })],
    captureClient: null,
    connections,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const status = await (await fetch(`${base}/api/connections`)).json();
  assert.deepEqual(status.connections, [{ id: 'duck-ai', connected: false, profile: '/tmp/profile' }]);

  const res = await fetch(`${base}/api/connect`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ provider: 'duck-ai' }),
  });
  assert.equal(res.status, 200);
  assert.deepEqual(await res.json(), { id: 'duck-ai', connected: true });
  assert.deepEqual(calls, [{ id: 'duck-ai', opts: { headless: false } }]);
});
