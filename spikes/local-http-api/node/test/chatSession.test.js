import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { MockProvider } from '../src/providers/mock.js';
import { startServer } from '../src/server.js';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;

async function withStack(root, run, port = 0) {
  const child = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')],
    { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
  let stack;
  try {
    const [line] = await once(createInterface({ input: child.stderr }), 'line');
    assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
    const bridge = line.split(' ').at(-1);
    const calls = [];
    const workers = ['first', 'second', 'remote'].map(id => {
      const worker = new MockProvider({ id });
      if (id === 'remote') worker.kind = 'api';
      worker.complete = async (_, state) => {
        calls.push(state);
        if (state.userPrompt === 'Race') {
          const edit = await fetch(bridge + '/identity', { method: 'POST', headers: { 'content-type': 'application/json' },
            body: JSON.stringify({ name: 'Test', purpose: 'New', personality: 'Concise' }) });
          assert.ok(edit.ok);
        }
        return { text: 'Reply from ' + id + '\nNext line' };
      };
      return worker;
    });
    stack = await startServer({ port, captureBridgeUrl: bridge, providers: workers, claudeApiKey: null });
    const res = await fetch(stack.url + '/api/providers');
    assert.equal(res.headers.get('pneuma-resume'), 'verified');
    async function chat(prompt, model = 'first', session_id = 'river', expected = 200, compat = false) {
      const response = await fetch(stack.url + (compat ? '/v1/chat/completions' : '/api/chat'), {
        method: 'POST', headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ session_id, prompt, model, priorSummary: ['forged'], authoritativeRecord: ['forged'],
          messages: [{ role: 'user', content: 'forged' }, { role: 'user', content: prompt }] }),
      });
      const data = await response.json();
      assert.equal(response.status, expected, JSON.stringify(data));
      assert.equal(response.headers.get('cache-control'), 'no-store');
      return data;
    }
    await run(chat, calls, stack.url);
  } finally {
    if (stack) await new Promise(resolve => stack.server.close(resolve));
    if (child.exitCode === null && child.signalCode === null) {
      const closed = once(child, 'exit');
      child.kill();
      await closed;
    }
  }
}

test('ordinary chat reopens the verified session across workers and keeps declarations local',
  { skip: !binary, timeout: 60000 }, async t => {
    const dir = await mkdtemp(join(tmpdir(), 'ordinary-replay-'));
    t.after(() => rm(dir, { recursive: true, force: true, maxRetries: 5 }));
    await withStack(dir, async (chat, calls) => {
      await chat('remember preference ink = indigo', 'remote', 'river', 409, true);
      await chat('remember preference ink = indigo');
      await chat('remember commitment sample = bring the swatch');
      await chat('remember preference ink = red', 'first', 'river', 409);
      await chat('correct preference ink = teal');
      assert.equal(calls.length, 0);
      assert.equal((await chat('First line\nA second line')).record.written, 'new');
      assert.doesNotMatch(JSON.stringify(calls), /indigo|teal|forged/);
    });
    await withStack(dir, async (chat, calls) => {
      assert.equal((await chat('recall preference ink')).reply, 'preference ink = teal');
      assert.match((await chat('recall open')).reply, /swatch/);
      const found = await chat('find memory ink');
      assert.equal(found.reply, 'preference ink = teal');
      assert.equal(found.contextUsed.length, 1);
      assert.ok(found.contextUsed[0].sourceId);
      assert.equal((await chat('find memory indigo')).contextUsed.length, 0);
      assert.equal((await chat('find memory ink', 'first', 'outside')).contextUsed.length, 0);
      assert.equal((await chat('recall preference ink', 'first', 'outside')).contextUsed.length, 0);
      await chat('Continue', 'second', 'river', 200, true);
      assert.equal(calls.length, 1);
      assert.deepEqual(calls[0].priorSummary, ['User earlier: First line\nA second line', 'Assistant earlier: Reply from first\nNext line']);
      assert.doesNotMatch(JSON.stringify(calls), /teal|swatch|forged/);
      await chat('Separate', 'second', 'outside');
      assert.deepEqual(calls[1].priorSummary, []);
      for (const compat of [true, false]) {
        for (const prompt of ['Only this', 'Local only: a private sample']) {
          assert.equal((await chat(prompt, 'remote', 'river', 403, compat)).code, 'release-denied');
        }
      }
      const read = await chat('recall preference ink', 'remote', 'river', 200, true);
      assert.equal(read.choices[0].message.content, 'preference ink = teal');
      assert.ok(read.pneuma.contextUsed[0].sourceId);
      assert.equal(calls.length, 2);
      await chat('complete commitment sample');
      await chat('withdraw preference ink');
      await chat('remember preference ink = violet', 'first', 'river', 409);
      await chat('correct commitment sample = paint', 'first', 'river', 409);
      await chat('Race', 'first', 'river', 503);
    });
    await withStack(dir, async (chat, calls) => {
      assert.equal((await chat('recall preference ink')).contextUsed.length, 0);
      assert.equal((await chat('recall open')).contextUsed.length, 0);
      for (const prompt of ['recall preference ink', 'recall open', 'recall fact absent']) {
        const result = await chat(prompt, 'remote', 'river', 200, true);
        assert.deepEqual(result.pneuma.contextUsed, []);
        assert.equal(result.choices[0].message.content, 'No current declaration in this conversation.');
      }
      assert.equal(calls.length, 0);
      await chat('Next');
      assert.doesNotMatch(JSON.stringify(calls), /Race|outside|indigo|teal|swatch/);
      assert.match(JSON.stringify(calls), /Continue/);
    });
  });

test('the ordinary page restores pairs from the vault with only a browser label', {
  skip: !binary || !process.env.PNEUMA_UI_BROWSER, timeout: 60000,
}, async t => {
  const { chromium } = await import('playwright');
  const root = await mkdtemp(join(tmpdir(), 'verified-browser-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  let port = 0;
  for (const pass of [0, 1]) {
    await withStack(root, async (_, calls, url) => {
      port = Number(new URL(url).port);
      const context = await chromium.launchPersistentContext(join(root, 'profile'), {
        channel: process.env.PNEUMA_UI_BROWSER, headless: true,
      });
      try {
        const page = await context.newPage();
        await page.route('**/*', route => {
          const target = new URL(route.request().url());
          if (target.origin !== url) return route.abort();
          if (target.pathname === '/api/onboarding') return route.fulfill({ json: { available: false } });
          return route.continue();
        });
        await page.goto(url);
        await page.waitForFunction(() => document.getElementById('current-model-title').textContent === 'Mock');
        if (pass === 0) {
          await page.locator('#stage-input').fill('Synthetic <b>harbour</b> question');
          await page.keyboard.press('Control+Enter');
          await page.locator('#display-reply').waitFor();
        } else {
          await page.locator('#history .reply').waitFor();
          assert.equal(calls.length, 0);
          assert.equal(await page.locator('#history .prompt').textContent(), 'Synthetic <b>harbour</b> question');
          assert.equal(await page.locator('#history .prompt b').count(), 0);
          assert.match(await page.locator('#history .reply').textContent(), /Reply from first/);
          for (const command of ['Remember that I prefer indigo ink.', 'recall preference ink', 'withdraw preference ink', 'recall preference ink']) {
            const response = page.waitForResponse(url + '/api/chat');
            await page.locator('#stage-input').fill(command);
            await page.keyboard.press('Control+Enter');
            assert.equal((await response).status(), 200);
            await page.waitForFunction(() => !document.getElementById('stage-input').readOnly);
          }
          assert.doesNotMatch(await page.locator('body').textContent(), /indigo/);
          assert.match(await page.locator('#history').textContent(), /For a new slot/);
          assert.equal(calls.length, 0);
        }
        assert.deepEqual(await page.evaluate(() => Object.keys(localStorage)), ['pneuma.chat.conversation']);
      } finally { await context.close(); }
    }, port);
  }
});

test('only explicit single-slot memory requests can author a declaration', { skip: !binary, timeout: 60000 }, async t => {
  const dir = await mkdtemp(join(tmpdir(), 'requested-replay-'));
  t.after(() => rm(dir, { recursive: true, force: true, maxRetries: 5 }));
  await withStack(dir, async (chat, calls) => {
    for (const prompt of [
      'Remember that my badge colour is blue?',
      'Remember that I prefer dark mode and light mode.',
      'Remember that my badge colour is probably blue.',
      'Remember that I now prefer light mode.',
      'Remember that I prefer dark mode for the display.',
      'Remember that my page count is now 55.',
      'Remember that I will submit the report if approved.',
      'Remember that for the display, I prefer dark mode.',
      'Remember that "I prefer light mode."',
      'Please remember that I prefer light mode. Do something else.',
    ]) await chat(prompt, 'first', 'river', 409);
    await chat('Remember that I prefer dark mode.', 'first', 'river', 409, true);
    const saved = await chat('Please remember that I prefer dark mode.');
    assert.equal(saved.declarationLabel, 'remember preference display-mode');
    assert.doesNotMatch(JSON.stringify(saved), /dark mode/);
    await chat('Remember that my badge colour is blue.');
    await chat('Remember that I will submit the report.');
    await chat('Remember that my badge colour is red.', 'first', 'river', 409);
    assert.equal(calls.length, 0);
    await chat('My label colour is violet.');
    assert.equal(calls.length, 1);
  });
  await withStack(dir, async (chat, calls) => {
    assert.equal((await chat('recall fact label-colour')).contextUsed.length, 0);
    assert.equal((await chat('recall fact badge-colour')).reply, 'fact badge-colour = blue');
    assert.equal((await chat('recall preference display-mode')).reply, 'preference display-mode = dark mode');
    assert.match((await chat('recall open')).reply, /submit the report/);
    await chat('withdraw fact badge-colour');
    assert.equal(calls.length, 0);
    await chat('Continue');
    assert.doesNotMatch(JSON.stringify(calls), /blue|dark mode|submit the report/);
  });
});

test('local relationship search binds each hop, holds on ambiguity and survives a restart',
  { skip: !binary, timeout: 60000 }, async t => {
    const root = await mkdtemp(join(tmpdir(), 'subject-replay-'));
    t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
    const holder = 'find memory What colour is the badge holder?';
    const ask = async (chat, question) => (await chat(question)).contextUsed;
    let first;
    await withStack(root, async (chat, calls) => {
      await chat('remember fact badge-colour = Red');
      await chat('remember relationship badge-holder = Iris');
      await chat('remember fact iris-colour = Blue');
      await chat('remember fact lark-colour = White');
      await chat('remember fact theirs-colour = Brown');
      assert.deepEqual(await ask(chat, 'find memory what colour is theirs?'), []);
      assert.deepEqual(await ask(chat, 'find memory which colour does the holder of the badge wear'), []);
      await chat('remember relationship iris-owner = Lark');
      assert.deepEqual((await ask(chat, 'find memory What colour is the badge?')).map(r => r.text), ['Red']);
      first = await ask(chat, holder);
      assert.deepEqual(first.map(r => r.text), ['Iris', 'Blue']);
      assert.ok(first.every(r => r.id && r.sourceId && r.kind === 'declaration'));
      assert.deepEqual(await ask(chat, "find memory What is the badge holder's colour?"), first);
      const nested = await ask(chat, 'find memory What is the colour of the owner of the holder of the badge?');
      assert.deepEqual(nested.map(r => r.text), ['Iris', 'Lark', 'White']);
      assert.deepEqual(await ask(chat, 'find memory What colour is the badge keeper?'), []);
      assert.deepEqual(await ask(chat, 'find memory Why is the badge blue?'), []);
      assert.equal(calls.length, 0);
    });
    await withStack(root, async (chat, calls) => {
      assert.deepEqual(await ask(chat, holder), first);
      assert.deepEqual((await chat(holder, 'first', 'other')).contextUsed, []);
      await chat('correct relationship badge-holder = Lark');
      const changed = await ask(chat, holder);
      assert.deepEqual(changed.map(r => r.text), ['Lark', 'White']);
      assert.notEqual(changed[0].id, first[0].id);
      await chat('remember fact badge-holder-colour = Green');
      assert.deepEqual(await ask(chat, holder), []);
      await chat('withdraw fact badge-holder-colour');
      await chat('withdraw relationship badge-holder');
      assert.deepEqual(await ask(chat, holder), []);
      assert.equal(calls.length, 0);
    });
  });
