import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createServer } from '../src/server.js';
import { RecallClient } from '../src/recallClient.js';
import { CaptureClient } from '../src/captureClient.js';

async function listen(t, options) {
  const server = createServer(options);
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  return 'http://127.0.0.1:' + server.address().port;
}

const search = (url, request) => fetch(url + '/api/recall', {
  method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(request),
});

test('read-only recall refuses missing local search, blank queries and oversized limits', async t => {
  const url = await listen(t, { providers: [], recallClient: new RecallClient('https://outside.invalid') });
  for (const query of ['', '  ', 'a b', 'x'.repeat(4097), 42]) {
    assert.equal((await search(url, {query})).status, 400);
  }
  for (const limit of [0, -1, 13, 0.5]) {
    assert.equal((await search(url, { query: 'notice', limit })).status, 400);
  }
  assert.equal((await search(url, { query: 'notice' })).status, 503);
  const old = await listen(t, { providers: [], recallClient: { async recall() { return { records: [] }; } } });
  assert.equal((await search(old, { query: 'notice' })).status, 503);
});

test('search forwards only query and limit, with no reservation, capture or generation', async t => {
  const calls = [];
  const record = { id: 'synthetic', kind: 'prompt', text: 'The workshop opens at ten.' };
  const unexpected = () => { calls.push('unexpected'); throw new Error('unexpected'); };
  const url = await listen(t, {
    providers: [{ id: 'only', complete: unexpected }], verifiedUse: true,
    captureClient: { recordTurn: unexpected }, identityClient: { get: unexpected },
    recallClient: { recall: unexpected, next: unexpected, async search(...args) {
      calls.push(args);
      return { records: [{ ...record, score: '100' }] };
    } },
  });
  const result = await search(url, { query: 'workshop', limit: 1, session_id: 'unused', binding: {} });
  assert.equal(result.status, 200);
  assert.equal(result.headers.get('cache-control'), 'no-store');
  assert.deepEqual(await result.json(), {records: [record]});
  assert.deepEqual(calls, [['workshop', 1]]);
});

test('cold local search has one bounded attempt and fails closed on timeout', async t => {
  const deadlines = [];
  t.mock.method(AbortSignal, 'timeout', ms => {
    deadlines.push(ms);
    return AbortSignal.abort(new DOMException('Timeout', 'TimeoutError'));
  });
  const url = await listen(t, {
    providers: [], recallClient: new RecallClient(await listen(t, { providers: [] })),
  });
  const response = await search(url, { query: 'workshop' });
  assert.equal(response.status, 503);
  assert.deepEqual(deadlines, [30_000]);
});

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
test('a local browser searches a real throwaway vault and explains a hit without calling a worker', {
  skip: !binary || !process.env.PNEUMA_UI_BROWSER, timeout: 45000,
}, async t => {
  const root = await mkdtemp(join(tmpdir(), 'offline-search-'));
  const bridge = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')],
    { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
  const closed = once(bridge, 'close');
  const lines = createInterface({ input: bridge.stderr });
  t.after(async () => {
    lines.close();
    bridge.kill();
    await closed;
    await rm(root, { recursive: true, force: true, maxRetries: 5 });
  });
  const [line] = await once(lines, 'line', {signal: AbortSignal.timeout(12000)});
  const [, address] = line.match(/^bridge listening at (http:\/\/127\.0\.0\.1:\d+)$/);
  const capture = new CaptureClient(address);
  const recallClient = new RecallClient(address);
  const saved = await capture.recordTurn({ sessionId: 'workshop', turnId: 'turn-1', model: 'synthetic',
    prompt: 'Store the small chisel in box C.', reply: 'Acknowledged.' });
  const calls = [];
  const url = await listen(t, {
    providers: [{ id: 'unused', label: 'Test', kind: 'test', complete() { calls.push('inference'); } }],
    captureClient: capture, recallClient,
  });
  const { chromium } = await import('playwright');
  const browser = await chromium.launch({ channel: process.env.PNEUMA_UI_BROWSER });
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, serviceWorkers: 'block' });
  page.setDefaultTimeout(7000);
  await page.route('**/*', route => {
    const target = new URL(route.request().url());
    if (target.origin !== url) {
      calls.push('external');
      return route.abort();
    }
    if (route.request().method() === 'POST') calls.push(target.pathname);
    return route.continue();
  });
  await page.goto(url);
  await page.locator('#recall-only').click();
  await page.locator('#stage-input').fill('chisel');
  await page.locator('#send').click();
  const hit = page.locator('#recall-excerpts li');
  await hit.waitFor();
  assert.equal(await hit.locator('code').textContent(), saved.prompt_id);
  assert.match(await hit.textContent(), /matches .*chisel/);
  assert.equal(await page.locator('#history').evaluate(node => node.childElementCount), 0);
  assert.deepEqual(calls, ['/api/recall']);
  assert.deepEqual((await recallClient.search('absent', 1)).records, []);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
});

test('a missing conversation reader never forwards a local memory query', async t => {
  const calls = [];
  const url = await listen(t, { providers: [{ id: 'test', kind: 'mock', label: 'Test',
    complete() { calls.push('sent'); } }] });
  const response = await fetch(url + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'fixture', model: 'test', prompt: 'Find  memory indigo' }),
  });
  assert.equal(response.status, 503);
  assert.deepEqual(calls, []);
});
