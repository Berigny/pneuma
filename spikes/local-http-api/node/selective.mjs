// Isolated trial. The server and bridge are the normal local chat processes.
// A deterministic provider quotes only the checked span and records its input.
import { JSDOM } from 'jsdom';
import { readFileSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { createServer } from './src/server.js';
import { CaptureClient } from './src/captureClient.js';
import { IdentityClient } from './src/identityClient.js';
import { RecallClient } from './src/recallClient.js';
import { renderPrompt } from './src/promptFormatter.js';

const [bridge, python, arm] = process.argv.slice(2);
assert.match(bridge, /^http:\/\/127\.0\.0\.1:\d+$/);
assert.ok(['standard', 'full', 'selective'].includes(arm));
const standard = arm === 'standard';
let raw = '';
process.stdin.setEncoding('utf8');
for await (const part of process.stdin) raw += part;
const prompts = JSON.parse(raw);
assert.ok(Array.isArray(prompts) && prompts.every(s => typeof s === 'string' &&
  s.length > 0 && s.length < 240 && s.trim() === s));
const workerPath = fileURLToPath(new URL('../../blind-recall/chat_run.py', import.meta.url));
const worker = spawn(python, ['-I', '-B', '-X', 'utf8', workerPath, '--worker'],
  { stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true });
const replies = createInterface({ input: worker.stdout })[Symbol.asyncIterator]();
const recall = new RecallClient(bridge);
const capture = new CaptureClient(bridge);
const history = [];
const ids = new Set();
let stats, selected, failure;
const clock = () => performance.now();

async function decide(question, rows) {
  const start = clock();
  const turns = rows.map(({ id, text }, i) => ({ id, text, day: i + 1, status: 'live' }));
  worker.stdin.write(JSON.stringify({ question, turns, indexed: arm !== 'full' }) + '\n');
  const message = await replies.next();
  assert.ok(!message.done, 'reader stopped');
  const result = JSON.parse(message.value);
  stats.readMs = clock() - start;
  stats.visited = result.counts.visited || 0;
  stats.reason = result.reason;
  stats.rows = rows.length;
  if (!result.packet) return [];
  const [id, value] = result.packet;
  const source = rows.find(row => row.id === id);
  assert.ok(source && source.text.includes(value));
  stats.citation = history.findIndex(row => row.id === id);
  assert.ok(stats.citation >= 0);
  return [{ id, text: value, kind: 'prompt' }];
}

const client = {
  async recall(question, limit) {
    try {
      const start = clock();
      if (standard) {
        const response = await recall.recall(question, limit);
        stats.vaultMs = clock() - start;
        const available = new Set();
        for (const item of response.records) {
          if (item.kind !== 'prompt') continue;
          const original = history.find(row => row.id === item.id);
          assert.ok(original && original.text === item.text);
          available.add(item.id);
        }
        for (const row of history.slice(-6)) available.add(row.id);
        selected = history.filter(row => available.has(row.id));
        return response;
      }
      // A closed statement goes to capture without reloading earlier chat.
      if (!question.endsWith('?')) return { records: [] };
      // The existing bridge can read all surviving pairs with an empty query.
      // The trial validates completeness before considering any exclusion.
      const response = await recall.recall('', 2 * history.length + 1);
      stats.vaultMs = clock() - start;
      const records = response.records.reverse();
      assert.equal(records.length, 2 * history.length);
      const rows = history.map((row, i) => {
        const prompt = records[2 * i], reply = records[2 * i + 1];
        assert.equal(prompt.kind, 'prompt');
        assert.equal(reply.kind, 'turn');
        assert.equal(prompt.id, row.id);
        assert.equal(reply.id, row.replyId);
        assert.equal(prompt.text, row.text);
        return prompt;
      });
      selected = await decide(question, rows);
      return { records: selected };
    } catch (err) {
      // The usual client recovers from recall errors. A failed trial must stop.
      failure = err;
      throw err;
    }
  }
};

const provider = {
  id: 'offline', label: 'Offline', kind: 'mock',
  async complete(sessionId, state) {
    if (failure) throw failure;
    const { userPrompt, priorSummary, authoritativeRecord } = state;
    const visible = [...priorSummary, ...authoritativeRecord];
    assert.equal(stats.context, undefined, 'unexpected provider retry');
    stats.context = visible;
    stats.bytes = Buffer.byteLength(renderPrompt(state));
    const bare = renderPrompt({ ...state, priorSummary: [], authoritativeRecord: [] });
    stats.contextBytes = stats.bytes - Buffer.byteLength(bare);
    if (!standard) assert.deepEqual(priorSummary, []);
    if (!userPrompt.endsWith('?')) return { text: 'Recorded.' };
    if (standard) {
      // Each source used for the baseline must be present in the actual
      // window or the returned vault records, including its entire text.
      for (const row of selected) assert.ok(visible.some(line => line.endsWith(': ' + row.text)));
      selected = await decide(userPrompt, selected);
    }
    if (!selected.length) return { text: 'Insufficient evidence.' };
    assert.ok(visible.some(line => line.includes(selected[0].text)));
    return { text: selected[0].text };
  }
};

const server = createServer({ providers: [provider], captureClient: capture, recallClient: client,
  identityClient: new IdentityClient(bridge), includeRecent: standard });
const results = [];
let dom;
try {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const address = 'http://127.0.0.1:' + server.address().port;
  const page = await (await fetch(address + '/')).text();
  assert.ok(page.includes('id="stage"') && page.includes('sidebar-right'));
  dom = new JSDOM(page, { runScripts: 'outside-only', url: address + '/' });
  const { window } = dom;
  const { document } = window;
  let response, ended;
  window.fetch = async (route, fields) => {
    try {
      assert.ok(['/api/chat', '/api/identity', '/api/providers', '/api/session/end'].includes(route));
      const start = clock();
      const res = await fetch(address + route, fields);
      assert.ok(res.ok, 'HTTP status ' + res.status);
      const data = await res.json();
      if (route === '/api/chat') {
        stats.ms = clock() - start;
        response = data;
      }
      if (route === '/api/session/end') ended = data.ended;
      return { ok: true, json: async () => data };
    } catch (err) {
      failure ||= err;
      throw err;
    }
  };
  const waitFor = async (check) => {
    const deadline = clock() + 30000;
    while (!check()) {
      if (failure) throw failure;
      assert.ok(clock() < deadline, 'UI did not finish a turn');
      await delay(3);
    }
  };
  window.eval(readFileSync(new URL('../public/app.js', import.meta.url), 'utf8'));
  await waitFor(() => document.querySelector('[data-model="offline"]'));
  for (const prompt of prompts) {
    stats = { citation: null, vaultMs: 0, readMs: 0, visited: 0, rows: 0 };
    selected = [];
    response = undefined;
    document.getElementById('stage-input').value = prompt;
    document.getElementById('input-form').dispatchEvent(new window.Event('submit', { cancelable: true }));
    await waitFor(() => response && document.getElementById('display-reply'));
    assert.equal(document.getElementById('display-reply').textContent, response.reply);
    assert.equal(document.querySelectorAll('[data-source-card]').length, response.contextUsed.length);
    const shown = response.contextUsed.map((item, i) => {
      document.querySelector('[data-source-card="' + i + '"]').click();
      assert.equal(document.querySelector('#source-cards .rc-id').textContent, item.id);
      const quote = document.querySelector('#source-cards .rc-quote').textContent;
      assert.equal(quote, item.text);
      return quote;
    });
    document.getElementById('stage').dispatchEvent(new window.MouseEvent('click', { bubbles: true }));
    const { prompt_id: id, reply_id: replyId, written } = response.record;
    assert.equal(written, 'new');
    for (const key of [id, replyId]) {
      assert.ok(key && !ids.has(key));
      ids.add(key);
    }
    if (!standard) {
      assert.deepEqual(response.contextUsed.map(r => [r.id, r.text]), selected.map(r => [r.id, r.text]));
    }
    history.push({ id, replyId, text: prompt });
    results.push({ ...stats, reply: response.reply, shown });
  }
  document.getElementById('end-session-btn').click();
  await waitFor(() => ended === true);
  process.stdout.write(JSON.stringify(results));
} finally {
  dom?.window.close();
  worker.stdin.end();
  worker.kill();
  server.close();
  server.closeAllConnections();
}
