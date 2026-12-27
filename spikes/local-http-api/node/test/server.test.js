// Tests for the local-http-api chat server and model switcher API.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';

import { createServer, defaultProviders } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { OllamaProvider } from '../src/providers/ollama.js';
import { OpenAiApiProvider } from '../src/providers/openaiApi.js';
import { ClaudeApiProvider } from '../src/providers/claudeApi.js';
import { CaptureClient } from '../src/captureClient.js';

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

test('default providers include API and Playwright kinds', () => {
  const providers = defaultProviders();
  const kinds = new Set(providers.map((p) => p.kind));
  assert.ok(kinds.has('mock'));
  assert.ok(kinds.has('api'));
  assert.ok(kinds.has('playwright'));
  assert.ok(providers.some((p) => p.id === 'ollama'));
  assert.ok(providers.some((p) => p.id === 'duck-ai'));
  assert.ok(providers.some((p) => p.id === 'google-search-ai'));
});

test('lists providers for the model switcher with kind metadata', async () => {
  const providers = [
    new MockProvider({ id: 'mock-a', label: 'Mock A' }),
    new OllamaProvider({ id: 'ollama-a', label: 'Ollama A' }),
  ];
  const server = createServer({ providers, captureClient: null });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await get(base, '/api/providers');
  assert.equal(res.status, 200);
  assert.deepEqual(res.json, [
    { id: 'mock-a', label: 'Mock A', kind: 'mock' },
    { id: 'ollama-a', label: 'Ollama A', kind: 'api' },
  ]);
  server.close();
});

test('routes prompt to selected provider and records prompt and reply with recall context', async () => {
  const bridge = await mockCaptureBridge();
  const mock = new MockProvider({
    responses: [{ promptContains: 'brake', text: 'Pads are 1.4 mm. Regards, Priya' }],
  });
  let seenIdentity = '';
  let seenRules = [];
  const origComplete = mock.complete.bind(mock);
  mock.complete = async (sid, input) => {
    seenIdentity = input.identity || '';
    seenRules = input.rules || [];
    return origComplete(sid, input);
  };
  const identityClient = {
    get: async () => ({ name: 'Aria', purpose: 'Test purpose', personality: 'warm' }),
  };
  const recallClient = {
    recall: async (query) => ({
      records: [{ id: 'sha256:recall1', kind: 'turn', text: 'Earlier brake inspection note.', grade: 'thin', score: '60' }],
    }),
  };
  const server = createServer({ providers: [mock], captureClient: new CaptureClient(bridge.url), recallClient, identityClient });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await post(base, '/api/chat', { session_id: 'chat-x', model: 'mock', prompt: 'brake status' });
  assert.equal(res.status, 200);
  assert.ok(res.json.reply.includes('1.4 mm'));
  assert.equal(bridge.calls.length, 1);
  assert.ok(bridge.calls[0].prompt.length > 0);
  assert.ok(bridge.calls[0].reply.length > 0);
  assert.ok(Array.isArray(res.json.contextUsed));
  assert.ok(seenIdentity.includes('Aria'));
  assert.ok(seenRules.some((r) => r.includes('Aria')));

  server.close();
  bridge.server.close();
});

test('rejects chat request without session_id or prompt', async () => {
  const server = createServer({ providers: [new MockProvider()], captureClient: null });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await post(base, '/api/chat', { model: 'mock' });
  assert.equal(res.status, 400);
  assert.ok(res.json.error);

  server.close();
});

test('OpenAI-compatible provider instantiates with API kind', () => {
  const p = new OpenAiApiProvider({ id: 'api-test', baseUrl: 'http://localhost:11434/v1' });
  assert.equal(p.kind, 'api');
  assert.equal(p.id, 'api-test');
});

test('ClaudeApiProvider calls Anthropic Messages API with x-api-key and returns text', async () => {
  const originalFetch = globalThis.fetch;
  let captured = null;
  globalThis.fetch = async (url, opts) => {
    captured = { url, headers: opts.headers, body: JSON.parse(opts.body) };
    return {
      ok: true,
      json: async () => ({
        model: 'claude-test-model',
        content: [{ type: 'text', text: 'Claude reply text' }],
      }),
    };
  };
  try {
    const p = new ClaudeApiProvider({ apiKey: 'sk-test-key', model: 'claude-test-model' });
    assert.equal(p.kind, 'api');
    const out = await p.complete('s1', 'Hello Claude');
    assert.equal(out.text, 'Claude reply text');
    assert.equal(out.captureMethod, 'anthropic-messages-api');
    assert.equal(captured.url, 'https://api.anthropic.com/v1/messages');
    assert.equal(captured.headers['x-api-key'], 'sk-test-key');
    assert.equal(captured.headers['anthropic-version'], '2023-06-01');
    assert.ok(captured.body.messages[0].content.includes('Hello Claude'));
  } finally {
    globalThis.fetch = originalFetch;
  }
});
