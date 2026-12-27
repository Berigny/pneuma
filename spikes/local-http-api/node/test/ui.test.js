// UI smoke tests using jsdom for the Pneumeral layout.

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

test('Pneumeral UI is served and contains brand and layout regions', async () => {
  const server = createServer({
    providers: [new MockProvider({ id: 'mock', label: 'Mock' })],
    captureClient: null,
    publicDir: PUBLIC_DIR,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;

  const html = await (await fetch(`${base}/`)).text();
  assert.ok(html.includes('Pneumeral'));
  assert.ok(html.includes('sidebar-left'));
  assert.ok(html.includes('sidebar-right'));
  assert.ok(html.includes('LEDGER RECORDS'));

  server.close();
});

test('UI groups providers, sends a prompt and escapes HTML in reply', async () => {
  const html = fs.readFileSync(path.join(PUBLIC_DIR, 'index.html'), 'utf8');
  const scriptText = fs.readFileSync(path.join(PUBLIC_DIR, 'app.js'), 'utf8');
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'http://localhost/' });
  const { window } = dom;
  const { document } = window;

  let chatCalls = [];
  window.fetch = async (url, opts) => {
    if (url === '/api/providers') {
      return {
        ok: true,
        json: async () => [
          { id: 'mock', label: 'Mock', kind: 'mock' },
          { id: 'ollama', label: 'Ollama', kind: 'api' },
          { id: 'duck-ai', label: 'Duck.ai', kind: 'playwright' },
        ],
      };
    }
    if (url === '/api/chat') {
      chatCalls.push(JSON.parse(opts.body));
      return {
        ok: true,
        json: async () => ({
          reply: 'Pads at <script>alert(1)</script> 1.4 mm. Regards, Priya',
          providerLabel: 'Mock',
          record: { prompt_id: 'sha256:aaaa', reply_id: 'sha256:bbbb', reply_grade: { grade: 'thin', score: '60' } },
        }),
      };
    }
    return { ok: true, json: async () => ({}) };
  };

  window.eval(scriptText);
  await new Promise((r) => setTimeout(r, 10));

  assert.ok(document.querySelectorAll('[data-model]').length === 3);
  assert.ok(document.getElementById('model-groups').textContent.includes('API models'));
  assert.ok(document.getElementById('model-groups').textContent.includes('Browser (Playwright) models'));

  document.getElementById('prompt-input').value = 'Do my brakes need work?';
  document.getElementById('prompt-form').dispatchEvent(new window.Event('submit', { cancelable: true }));

  await new Promise((r) => setTimeout(r, 120));

  assert.equal(chatCalls.length, 1);
  const assistant = document.querySelectorAll('.message.assistant');
  assert.equal(assistant.length, 1);
  assert.ok(assistant[0].textContent.includes('Pads at'));
  assert.ok(!assistant[0].innerHTML.includes('<script>'));
  assert.ok(document.getElementById('record-cards').children.length === 1);
});
