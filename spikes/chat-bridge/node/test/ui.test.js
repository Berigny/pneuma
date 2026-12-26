// UI smoke tests using jsdom. No browser, no network.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';

import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');

function loadDom(html, scriptText) {
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  dom.window.eval(scriptText);
  return dom;
}

test('static chat UI files are served by the chat server', async () => {
  const server = createServer({
    providers: [new MockProvider({ id: 'mock', label: 'Mock' })],
    captureClient: null,
    publicDir: PUBLIC_DIR,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const addr = server.address();
  const base = `http://127.0.0.1:${addr.port}`;

  const html = await (await fetch(`${base}/`)).text();
  assert.ok(html.includes('id="prompt-form"'));
  assert.ok(html.includes('id="provider-select"'));

  const js = await (await fetch(`${base}/app.js`)).text();
  assert.ok(js.includes('escapeHtml'));

  server.close();
});

test('UI loads providers, sends a prompt and escapes replies', async () => {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const scriptText = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const dom = loadDom(html, scriptText);
  const { window } = dom;
  const { document } = window;

  const providers = [
    { id: 'mock', label: 'Mock' },
    { id: 'duck-ai', label: 'Duck.ai' },
  ];
  let chatCalls = [];

  window.fetch = async (url, opts) => {
    if (url === '/api/providers') {
      return { ok: true, json: async () => providers };
    }
    if (url === '/api/chat') {
      const body = JSON.parse(opts.body);
      chatCalls.push(body);
      return {
        ok: true,
        json: async () => ({
          reply: 'Reply with <script>alert(1)</script> and & text. Regards, Priya',
          providerLabel: 'Mock',
          record: { reply_grade: { grade: 'thin' } },
        }),
      };
    }
    if (url === '/api/session/end') {
      return { ok: true, json: async () => ({ ended: true }) };
    }
    throw new Error('unexpected fetch: ' + url);
  };

  // Re-run init after fetch is mocked.
  window.eval(scriptText);

  // Wait a tick for providers to load.
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(document.getElementById('provider-select').children.length, 2);

  const input = document.getElementById('prompt-input');
  input.value = 'Do my brakes need work?';
  document.getElementById('prompt-form').dispatchEvent(new window.Event('submit', { cancelable: true }));

  await new Promise((r) => setTimeout(r, 10));

  const messages = Array.from(document.querySelectorAll('.message'));
  assert.equal(messages.length, 2);
  assert.equal(messages[0].className, 'message user');
  assert.ok(messages[0].textContent.includes('Do my brakes need work?'));
  assert.equal(messages[1].className, 'message assistant');
  assert.ok(messages[1].textContent.includes('Reply with'));
  assert.ok(!messages[1].innerHTML.includes('<script>'), 'script tag must be escaped');
  assert.ok(messages[1].innerHTML.includes('&lt;script&gt;'));
  assert.equal(chatCalls.length, 1);
  assert.equal(chatCalls[0].model, 'mock');
  assert.ok(chatCalls[0].session_id);
});
