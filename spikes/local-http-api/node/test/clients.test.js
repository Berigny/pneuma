// Tests for client detection and the health-check endpoint (E73-T03).

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { detectClients } from '../src/clients.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function fakeRun(present, versions = {}) {
  return async (command, args) => {
    if (command === 'which' || command === 'where') {
      if (present.includes(args[0])) return { stdout: `/usr/local/bin/${args[0]}\n`, stderr: '' };
      throw new Error('not found');
    }
    if (versions[command]) return { stdout: versions[command] + '\n', stderr: '' };
    throw new Error('probe failed');
  };
}

test('detectClients reports detected, unverified and missing clients honestly', async () => {
  const report = await detectClients({
    run: fakeRun(['claude', 'codex'], { claude: '1.2.3 (Claude Code)' }),
    fetchImpl: async () => ({ ok: true }),
    bridgeUrl: 'http://127.0.0.1:1',
  });
  const byId = Object.fromEntries(report.clients.map((c) => [c.id, c]));
  assert.equal(byId['claude-code'].state, 'detected');
  assert.equal(byId['claude-code'].version, '1.2.3 (Claude Code)');
  assert.equal(byId.codex.state, 'detected-unverified');
  assert.equal(byId.ollama.state, 'not-found');
  assert.equal(byId.ollama.detected, false);
  assert.equal(report.bridge.state, 'healthy');
  assert.equal(report.chat.state, 'healthy');
});

test('detectClients reports an unreachable bridge and a missing bridge configuration', async () => {
  const unreachable = await detectClients({
    run: fakeRun([]),
    fetchImpl: async () => { throw new Error('connect ECONNREFUSED'); },
    bridgeUrl: 'http://127.0.0.1:9',
  });
  assert.equal(unreachable.bridge.state, 'unreachable');
  assert.ok(unreachable.bridge.detail.includes('ECONNREFUSED'));

  const unconfigured = await detectClients({ run: fakeRun([]) });
  assert.equal(unconfigured.bridge.state, 'not-configured');

  const unhealthy = await detectClients({
    run: fakeRun([]),
    fetchImpl: async () => ({ ok: false, status: 503 }),
    bridgeUrl: 'http://127.0.0.1:9',
  });
  assert.equal(unhealthy.bridge.state, 'unhealthy');
});

test('GET /api/clients returns the detector report', async (t) => {
  const report = {
    chat: { state: 'healthy' },
    bridge: { state: 'healthy' },
    clients: [{ id: 'claude-code', label: 'Claude Code', detected: true, state: 'detected' }],
    checked_at: 'now',
  };
  const server = createServer({
    providers: [new MockProvider({ id: 'mock' })],
    captureClient: null,
    clientDetector: async ({ bridgeUrl }) => {
      assert.equal(bridgeUrl, 'http://127.0.0.1:58557');
      return report;
    },
    bridgeHealthUrl: 'http://127.0.0.1:58557',
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;
  const res = await fetch(`${base}/api/clients`);
  assert.equal(res.status, 200);
  assert.deepEqual(await res.json(), report);
});
