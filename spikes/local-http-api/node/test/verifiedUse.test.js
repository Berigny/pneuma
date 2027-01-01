import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { CaptureClient } from '../src/captureClient.js';
import { RecallClient } from '../src/recallClient.js';
import { MockProvider } from '../src/providers/mock.js';
import { createServer } from '../src/server.js';

const quote = 'Amber panels travel through the southern gate after every second quiet bell';
const prompt = 'Beacon';
const provider = () => new MockProvider({ responses: [{ text: quote }] });

async function chat(t, options) {
  const server = createServer({ providers: [provider()], ...options });
  t.after(() => server.close());
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const response = await fetch('http://127.0.0.1:' + server.address().port + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'new', prompt, receipt: 'forged' }),
  });
  const result = await response.json();
  assert.equal(response.status, 200, JSON.stringify(result));
  assert.ok(!JSON.stringify(result).includes('private-receipt'));
  return result;
}

test('only a bound recall can supply a receipt and it stays outside the prompt', async (t) => {
  for (const verifiedUse of [false, true]) {
    let record;
    let binding;
    const model = provider();
    const complete = model.complete.bind(model);
    model.complete = (sid, state) => {
      assert.ok(!JSON.stringify(state).includes('private-receipt'));
      return complete(sid, state);
    };
    await chat(t, { verifiedUse, providers: [model],
      recallClient: { recall: async (_, limit, b) => {
        binding = b;
        return { receipt: 'private-receipt', records: [] };
      } },
      captureClient: { recordTurn: async (r) => { record = r; return {}; } },
    });
    assert.equal(record.receipt, verifiedUse ? 'private-receipt' : undefined);
    assert.deepEqual(binding, verifiedUse ? { session_id: 'new', turn_id: record.turnId } : undefined);
  }
});

test('a bridge ignoring the binding cannot supply trial context', async (t) => {
  const result = await chat(t, { verifiedUse: true,
    recallClient: { recall: async () => ({ records: [{ id: 'foreign', text: 'Other scope.' }] }) },
  });
  assert.deepEqual(result.contextUsed, []);
});

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
test('scripted chat earns a verified citation through both HTTP layers',
  { skip: !binary, timeout: 30000 }, async (t) => {
    const root = await mkdtemp(join(tmpdir(), 'verified-chat-'));
    const child = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')],
      { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
    t.after(async () => {
      if (child.exitCode === null && child.signalCode === null) {
        const closed = once(child, 'exit');
        child.kill();
        await closed;
      }
      await rm(root, { recursive: true, force: true });
    });
    const lines = createInterface({ input: child.stderr });
    const [line] = await once(lines, 'line');
    assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
    const url = line.split(' ').at(-1);
    const captureClient = new CaptureClient(url);
    const recallClient = new RecallClient(url);
    const source = await captureClient.recordTurn({ sessionId: 'origin', turnId: '1',
      model: 'mock', prompt: 'Describe the panels', reply: prompt + '. ' + quote });
    const result = await chat(t, { captureClient, recallClient, verifiedUse: true });
    assert.equal(result.contextUsed[0].id, source.reply_id);
    assert.equal(result.record.reply_grade.linked, '3');
    assert.equal(result.record.reply_grade.constraint, '1');
    assert.equal(result.record.reply_grade.adaptation, '0');
    assert.equal(result.record.reply_grade.score, '0');
  });

test('two chat servers and two bridge processes resume the same conversation',
  { skip: !binary, timeout: 30000 }, async (t) => {
    const dir = await mkdtemp(join(tmpdir(), 'resume-chat-'));
    t.after(() => rm(dir, { recursive: true, force: true }));
    const results = [];
    for (let pass = 0; pass < 2; pass++) {
      const child = spawn(binary, ['--vault', join(dir, 'vault'), '--keys', join(dir, 'keys')],
        { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
      try {
        const [line] = await once(createInterface({ input: child.stderr }), 'line');
        assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
        const url = line.split(' ').at(-1);
        const captureClient = new CaptureClient(url);
        const recallClient = new RecallClient(url);
        if (pass === 0) {
          await captureClient.recordTurn({ sessionId: 'origin', turnId: '1', model: 'mock',
            prompt: 'Describe the panels', reply: prompt + '. ' + quote });
        }
        const result = await chat(t, { captureClient, recallClient, verifiedUse: true });
        results.push(result.record);
        assert.equal(result.record.written, 'new');
        assert.equal(result.record.reply_grade.linked, pass ? '4' : '3');
        assert.equal(result.record.reply_grade.constraint, '1');
      } finally {
        if (child.exitCode === null && child.signalCode === null) {
          const closed = once(child, 'exit');
          child.kill();
          await closed;
        }
      }
    }
    assert.notEqual(results[0].prompt_id, results[1].prompt_id);
    assert.notEqual(results[0].reply_id, results[1].reply_id);
  });

test('the opt-in page resumes on a cold browser, server and bridge with only a label', {
  skip: !binary || !process.env.PNEUMA_UI_BROWSER, timeout: 60000,
}, async (t) => {
  const { chromium } = await import('playwright');
  const dir = await mkdtemp(join(tmpdir(), 'resume-page-'));
  t.after(() => rm(dir, { recursive: true, force: true, maxRetries: 5 }));
  let port = 0;
  let label;
  for (const pass of [0, 1]) {
    const child = spawn(binary, ['--vault', join(dir, 'vault'), '--keys', join(dir, 'keys')],
      { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
    let context;
    let server;
    try {
      const [line] = await once(createInterface({ input: child.stderr }), 'line');
      assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
      const url = line.split(' ').at(-1);
      const captureClient = new CaptureClient(url);
      if (!pass) {
        await captureClient.recordTurn({ sessionId: 'seed', turnId: 'seed', model: 'mock',
          prompt: 'Describe the panels', reply: prompt + '. ' + quote });
      }
      server = createServer({ providers: [provider()], captureClient,
        recallClient: new RecallClient(url), verifiedUse: true });
      server.listen(port, '127.0.0.1');
      await once(server, 'listening');
      port = server.address().port;
      const origin = 'http://127.0.0.1:' + port;
      context = await chromium.launchPersistentContext(join(dir, 'profile'), {
        channel: process.env.PNEUMA_UI_BROWSER, headless: true,
      });
      const page = await context.newPage();
      await page.route('**/*', route => new URL(route.request().url()).origin === origin
        ? route.continue() : route.abort());
      await page.goto(origin);
      await page.waitForFunction(() => document.getElementById('current-model-title').textContent === 'Mock');
      const result = page.waitForResponse(origin + '/api/chat');
      await page.locator('#stage-input').fill(prompt);
      await page.keyboard.press('Control+Enter');
      const response = await result;
      const sent = response.request().postDataJSON();
      if (!pass) label = sent.session_id;
      assert.equal(sent.session_id, label);
      assert.deepEqual(await page.evaluate(() => ({ ...localStorage })), { 'pneuma.trial.conversation': label });
      const data = await response.json();
      assert.equal(response.status(), 200, JSON.stringify(data));
      assert.equal(data.record.written, 'new');
      assert.equal(data.record.reply_grade.linked, pass ? '4' : '3');
      assert.ok(data.contextUsed.some(item => item.text.includes(quote)));
      if (pass) {
        await page.locator('#new-chat-btn').click();
        const fresh = await page.evaluate(() => localStorage.getItem('pneuma.trial.conversation'));
        assert.ok(fresh && fresh !== label);
        await page.locator('#menu-btn').click();
        await page.locator('#end-session-btn').click();
        await page.waitForFunction(id => localStorage.getItem('pneuma.trial.conversation') !== id, fresh);
      }
    } finally {
      await context?.close();
      if (server) await new Promise(resolve => server.close(resolve));
      if (child.exitCode === null && child.signalCode === null) {
        const closed = once(child, 'exit');
        child.kill();
        await closed;
      }
    }
  }
});

test('a changed position with an unchanged turn number withholds local history before dispatch', async t => {
  const snapshot = { session_id: 'river', read_position: 'cut1', next_turn: 'turn-2',
    identity_id: 'owner', profile: { name: 'Test' }, recent: [{ prompt: 'Private fixture', reply: 'Private' }] };
  let position = 'cut1';
  const sent = [];
  const worker = provider();
  worker.complete = async (_, state) => { sent.push(state); return { text: 'Unexpected' }; };
  const server = createServer({
    providers: [worker], verifiedUse: true,
    chatSession: { read: async () => ({ ...snapshot, read_position: position }), command: async () => null },
    recallClient: { next: async () => {
      position = 'cut2';
      return { next_turn: 'turn-2', receipt: 'next-synthetic', records: [] };
    } },
  });
  t.after(() => server.close());
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const response = await fetch('http://127.0.0.1:' + server.address().port + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'river', prompt: 'Continue', model: worker.id }),
  });
  assert.equal(position, 'cut2');
  assert.ok(response.status >= 400);
  assert.deepEqual(sent, []);
  assert.doesNotMatch(await response.text(), /Private fixture/);
});
