// UI smoke tests using jsdom for the Pneumeral stage UI.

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

test('Pneumeral stage UI is served and contains brand and stage', async (t) => {
  const server = createServer({
    providers: [new MockProvider({ id: 'mock', label: 'Mock' })],
    captureClient: null,
    publicDir: PUBLIC_DIR,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const html = await (await fetch(`${base}/`)).text();
  assert.ok(html.includes('Pneumeral'));
  assert.ok(html.includes('id="stage"'));
  assert.ok(html.includes('sidebar-right'));
});

test('UI groups providers, sends a prompt, displays reply with underline links and clears on click', async () => {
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
          { id: 'claude-api', label: 'Claude API', kind: 'api' },
        ],
      };
    }
    if (url === '/api/identity') {
      return { ok: true, json: async () => ({ name: 'Mira', purpose: 'Test', personality: 'Calm' }) };
    }
    if (url === '/api/chat') {
      chatCalls.push(JSON.parse(opts.body));
      return {
        ok: true,
        json: async () => ({
          reply: 'Brake pads measure 1.4 mm today and need replacement.',
          providerLabel: 'Mock',
          contextUsed: [{ id: 'sha256:src1', kind: 'turn', grade: 'thin', score: '60', text: 'Inspection note: brake pads measure 1.4 mm today at the workshop' }],
          record: { prompt_id: 'sha256:p1', reply_id: 'sha256:r1', reply_grade: { grade: 'thin', score: '60' } },
        }),
      };
    }
    return { ok: true, json: async () => ({}) };
  };

  window.eval(scriptText);
  await new Promise((r) => setTimeout(r, 20));

  assert.ok(document.querySelectorAll('[data-model]').length === 2);
  assert.ok(document.getElementById('identity-name').textContent === 'Mira');

  // Initially in input mode with an up arrow.
  assert.ok(document.getElementById('stage-input'));
  assert.ok(document.querySelector('.up-arrow-btn'));

  // Send prompt via form submit.
  document.getElementById('stage-input').value = 'Do brakes need work?';
  document.getElementById('input-form').dispatchEvent(new window.Event('submit', { cancelable: true }));
  await new Promise((r) => setTimeout(r, 50));

  assert.equal(chatCalls.length, 1);
  // Now in display mode showing full reply with underlined pertinent part.
  assert.ok(document.getElementById('display-reply'));
  const replyEl = document.getElementById('display-reply');
  assert.ok(replyEl.textContent.includes('Brake pads'));
  assert.ok(!replyEl.innerHTML.includes('<script>'));

  // Underline connection span on pertinent phrase exists.
  const underlines = document.querySelectorAll('.conn-underline');
  assert.ok(underlines.length >= 1);

  // Source cards on RHS.
  assert.ok(document.querySelectorAll('#source-cards .record-card').length >= 1);

  // History cards on RHS (date order, one entry so far).
  assert.equal(document.querySelectorAll('#history-cards .record-card').length, 1);

  // Click stage background clears to input mode and shows history.
  stageClick();
  assert.ok(document.getElementById('stage-input'));
  assert.ok(document.querySelectorAll('#history-cards .record-card').length === 1);

  function stageClick() {
    document.getElementById('stage').dispatchEvent(new window.MouseEvent('click', { bubbles: true }));
  }
});
