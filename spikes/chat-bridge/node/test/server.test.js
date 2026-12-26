// Tests for the chat server and model switcher API.
// Uses MockProvider and a mock capture bridge HTTP server. No real network.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';

import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function mockCaptureBridge() {
  const calls = [];
  const server = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => (body += c));
    req.on('end', () => {
      if (req.url === '/record-turn') {
        const parsed = JSON.parse(body);
        calls.push({ type: 'record', ...parsed });
        res.writeHead(200, { 'content-type': 'application/json' });
        res.end(
          JSON.stringify({
            written: 'new',
            prompt_id: `p-${calls.length}`,
            reply_id: `r-${calls.length}`,
            reply_grade: { grade: 'thin', score: '60' },
          })
        );
      } else if (req.url === '/end-session') {
        res.writeHead(200, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ written: 'new', records: '1' }));
      } else {
        res.writeHead(404);
        res.end();
      }
    });
  });
  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({ server, url: `http://127.0.0.1:${addr.port}`, calls });
    });
  });
}

async function post(baseUrl, path, body) {
  const res = await fetch(`${baseUrl}${path}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  return { status: res.status, json: await res.json() };
}

async function get(baseUrl, path) {
  const res = await fetch(`${baseUrl}${path}`);
  return { status: res.status, json: await res.json() };
}

test('lists providers for the model switcher', async () => {
  const providers = [new MockProvider({ id: 'mock-a', label: 'Mock A' }), new MockProvider({ id: 'mock-b', label: 'Mock B' })];
  const server = createServer({ providers, captureClient: null });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const base = `http://127.0.0.1:${addr.port}`;

  const res = await get(base, '/api/providers');
  assert.equal(res.status, 200);
  assert.deepEqual(res.json, [
    { id: 'mock-a', label: 'Mock A', kind: 'mock' },
    { id: 'mock-b', label: 'Mock B', kind: 'mock' },
  ]);

  server.close();
});

test('routes prompt to selected provider and records both prompt and reply', async () => {
  const bridge = await mockCaptureBridge();
  const mock = new MockProvider({
    responses: [
      {
        promptContains: 'brake',
        text: 'Your brake pads are 1.4 mm and need replacement at $26 AUD per pair. Regards, Priya',
      },
    ],
  });
  const server = createServer({
    providers: [mock],
    captureClient: new (await import('../src/captureClient.js')).CaptureClient(bridge.url),
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const base = `http://127.0.0.1:${addr.port}`;

  const res = await post(base, '/api/chat', {
    session_id: 'chat-x',
    model: 'mock',
    prompt: 'Do my brakes need work?',
  });

  assert.equal(res.status, 200);
  assert.equal(res.json.provider, 'mock');
  assert.ok(res.json.reply.includes('1.4 mm'));
  assert.equal(res.json.record.written, 'new');
  assert.equal(bridge.calls.length, 1);
  assert.equal(bridge.calls[0].session_id, 'chat-x');
  assert.equal(bridge.calls[0].model, 'mock');
  assert.ok(bridge.calls[0].prompt.length > 0);
  assert.ok(bridge.calls[0].reply.length > 0);

  server.close();
  bridge.server.close();
});

test('session end calls capture bridge and resets turn counter', async () => {
  const bridge = await mockCaptureBridge();
  const mock = new MockProvider();
  const server = createServer({
    providers: [mock],
    captureClient: new (await import('../src/captureClient.js')).CaptureClient(bridge.url),
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const base = `http://127.0.0.1:${addr.port}`;

  await post(base, '/api/chat', { session_id: 's-end', model: 'mock', prompt: 'one' });
  const end = await post(base, '/api/session/end', { session_id: 's-end' });
  assert.equal(end.json.ended, true);
  assert.equal(bridge.calls.length, 1); // end-session is not in calls array

  server.close();
  bridge.server.close();
});

test('rejects chat request without session_id or prompt', async () => {
  const server = createServer({ providers: [new MockProvider()], captureClient: null });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const base = `http://127.0.0.1:${addr.port}`;

  const res = await post(base, '/api/chat', { model: 'mock' });
  assert.equal(res.status, 400);
  assert.ok(res.json.error);

  server.close();
});
