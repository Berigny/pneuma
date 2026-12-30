// Paired conversation tests. All turns are synthetic and stay local.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as settle } from 'node:timers/promises';
import { JSDOM } from 'jsdom';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';
import { preview } from '../paired-preview.mjs';

const read = file => readFileSync(new URL('../../public/' + file, import.meta.url), 'utf8');
const ok = payload => ({ ok: true, json: async () => payload });

async function client(t, handler, reduce = false, options = {}) {
  const dom = new JSDOM(read('index.html'), { runScripts: 'outside-only', url: 'http://localhost/' });
  t.after(() => dom.window.close());
  const win = dom.window;
  const doc = win.document;
  const get = id => doc.getElementById(id);
  const calls = [];
  // jsdom has no modal lifecycle or layout. Exercise native focus trapping
  // and scrolling separately in the browser preview.
  win.HTMLDialogElement.prototype.showModal ??= function () { this.open = true; };
  win.HTMLDialogElement.prototype.close ??= function () { this.open = false; };
  win.HTMLElement.prototype.scrollIntoView = () => {};
  const errors = [];
  win.addEventListener('error', event => errors.push(event.message));
  t.after(() => assert.deepEqual(errors, []));
  win.requestAnimationFrame = cb => cb();
  win.matchMedia = () => ({ matches: reduce, addEventListener() {} });
  if (options.offline) Object.defineProperty(win.navigator, 'onLine', { value: false });
  win.fetch = async (path, init) => {
    const data = init?.body && JSON.parse(init.body);
    if (path === '/api/providers') return options.providerResponse ?? ok([
      { id: 'mock', label: 'Mock', kind: 'mock' },
      { id: 'second', label: 'Second', kind: 'api' },
    ]);
    if (path === '/api/identity' && !data) return ok({ name: 'Mira' });
    if (path === '/api/leaderboard') return ok({ fullScore: 336, providers: [], entries: [] });
    calls.push([path, data]);
    return handler(path, data);
  };
  win.eval(read('app.js'));
  if (options.onboarding) win.eval(read('onboarding.js'));
  await settle();
  async function send(text) {
    get('stage-input').value = text;
    get('stage-input').dispatchEvent(new win.Event('input'));
    get('input-form').requestSubmit();
    await settle();
  }
  return { win, doc, get, calls, send };
}

test('chat server serves the paired page and its client', async t => {
  const server = createServer({ providers: [new MockProvider({ id: 'mock', label: 'Mock' })] });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const base = 'http://127.0.0.1:' + server.address().port;
  for (const [path, file] of [['/', 'index.html'], ['/styles.css', 'styles.css'], ['/app.js', 'app.js']]) {
    const response = await fetch(base + path);
    assert.equal(response.status, 200);
    assert.equal(await response.text(), read(file));
  }
});

test('one row per turn, newest first, with provider, session and identity retained', async t => {
  const { get, doc, send, calls } = await client(t, (_, data) => ok({ reply: 'For ' + data.prompt }));
  get('model-btn').click();
  assert.equal(doc.querySelectorAll('[data-model]').length, 2);
  get('model-filter').value = 'second';
  get('model-filter').dispatchEvent(new doc.defaultView.Event('input'));
  assert.equal(doc.querySelectorAll('[data-model]').length, 1);
  doc.querySelector('[data-model="second"]').click();
  await send('One');
  await send('Two');
  assert.equal(calls[0][1].model, 'second');
  assert.equal(calls[0][1].session_id, calls[1][1].session_id);
  assert.deepEqual(Array.from(doc.querySelectorAll('.turn'), row =>
    ['.speaker', '.prompt', '.reply'].map(k => row.querySelector(k).textContent)),
    [['Mira', 'Two', 'For Two'], ['Mira', 'One', 'For One']]);
  get('new-chat-btn').click();
  assert.equal(get('history').childElementCount, 0);
  await send('Three');
  assert.notEqual(calls[1][1].session_id, calls[2][1].session_id);
});

test('an exact phrase opens only its own record even after newer turns', async t => {
  const { get, doc, send } = await client(t, (_, data) => ok({
    reply: '**Brake pads measure 1.4 mm** today.',
    contextUsed: [{ id: 'no', text: 'Inspect tyres' },
      { id: 'source-' + data.prompt, kind: 'turn', grade: 'thin', text: 'Check brake pads measure 1.4 mm.' }],
    record: { prompt_id: 'prompt-' + data.prompt, reply_id: 'reply-' + data.prompt, reply_grade: { grade: 'thin' } },
  }));
  await send('old');
  await send('new');
  const link = doc.querySelector('.turn:last-child strong a');
  assert.equal(link.textContent, 'Brake pads measure 1.4 mm');
  link.click();
  assert.equal(get('sources').open, true);
  assert.equal(doc.activeElement.closest('.record-card').querySelector('code').textContent, 'source-old');
  assert.equal(doc.querySelector('mark').textContent, 'brake pads measure 1.4 mm');
  assert.match(get('turn-details').textContent, /reply-old/);
  assert.doesNotMatch(get('turn-details').textContent, /reply-new/);
  get('sources').close();
  doc.querySelector('.turn .records').click();
  assert.equal(doc.querySelector('.rc-id').textContent, 'no');
  doc.querySelector('[data-source-card="1"]').click();
  assert.match(get('source-cards').textContent, /source-new/);
  assert.doesNotMatch(get('source-cards').textContent, /source-old/);
});

test('single words, partial words, missing IDs and disconnected phrases do not turn into links', async t => {
  const { doc, send } = await client(t, () => ok({
    reply: 'The replacement chart shows blue badges.',
    contextUsed: [
      { id: 'a', text: 'replacement' }, { id: 'b', text: 'placement chart' },
      { id: 'c', text: 'shows green blue badgestrings' }, { text: 'replacement chart' },
    ],
  }));
  await send('Read it');
  assert.equal(doc.querySelector('a.conn-underline'), null);
  doc.querySelector('.records').click();
  assert.equal(doc.querySelectorAll('.record-card').length, 4);
  doc.querySelector('[data-source-card="2"]').click();
  assert.equal(doc.querySelector('.rc-id').textContent, 'c');
  assert.equal(doc.querySelector('.rc-quote').textContent, 'shows green blue badgestrings');
});

test('prompts, replies, markup and related text stay inert', async t => {
  const payload = '<img src=x onerror=alert(1)>';
  const { doc, send } = await client(t, () => ok({
    reply: '**Example material** ' + payload,
    contextUsed: [{ id: payload, kind: payload, text: payload + ' Example material' }],
  }));
  await send(payload);
  doc.querySelector('.conn-underline').click();
  assert.equal(doc.querySelectorAll('img').length, 0);
  for (const selector of ['.prompt', '.reply', '.record-card']) {
    assert.ok(doc.querySelector(selector).textContent.includes(payload));
  }
});

test('one in-flight request, failed prompt restored and no false session reset', async t => {
  let release;
  const { get, send, calls } = await client(t, () => new Promise(resolve => { release = resolve; }));
  await send('Try again');
  assert.equal(get('new-chat-btn').disabled, true);
  get('input-form').requestSubmit();
  assert.equal(calls.length, 1);
  release({ ok: false, json: async () => ({ error: 'Unavailable' }) });
  await settle();
  assert.equal(get('stage-input').value, 'Try again');
  assert.equal(get('history').childElementCount, 0);
  await send('OK');
  release(ok({ reply: 'Ready' }));
  await settle();
  get('menu-btn').click();
  get('end-session-btn').click();
  release({ ok: false, json: async () => ({ error: 'Offline' }) });
  await settle();
  assert.equal(get('history').childElementCount, 1);
  get('end-session-btn').click();
  assert.equal(calls.at(-1)[1].session_id, calls[0][1].session_id);
  release(ok({ ended: true }));
  await settle();
  assert.equal(get('history').childElementCount, 0);
});

test('keyboard settings and identity editing do not rewrite older speakers', async t => {
  const { win, get, send, doc } = await client(t, (path, data) => ok(path === '/api/chat' ? { reply: 'OK' } : data));
  await send('Before');
  doc.dispatchEvent(new win.KeyboardEvent('keydown', { key: 'k', ctrlKey: true }));
  assert.equal(doc.activeElement, get('model-filter'));
  get('edit-identity-btn').click();
  get('identity-name-input').value = 'Lake';
  get('identity-form').requestSubmit();
  await settle();
  get('settings').close();
  await send('After');
  assert.deepEqual(Array.from(doc.querySelectorAll('.speaker'), node => node.textContent), ['Lake', 'Mira']);
});

test('shared split shifts on scroll, reverses at the top and stays fixed with reduced motion', async t => {
  for (const reduce of [false, true]) {
    const { doc, win } = await client(t, () => ok({}), reduce);
    const split = () => doc.documentElement.style.getPropertyValue('--split');
    const start = split();
    win.scrollY = 300;
    win.dispatchEvent(new win.Event('scroll'));
    if (reduce) assert.equal(split(), start);
    else assert.match(split(), /31%/);
    win.scrollY = 0;
    win.dispatchEvent(new win.Event('scroll'));
    assert.equal(split(), start);
  }
});

test('offline demonstration is self-contained and separate from the actual page', () => {
  assert.doesNotMatch(preview(), /src="\/app.js"|href="\/styles.css"/);
  assert.doesNotMatch(read('index.html') + read('app.js'), /covered courtyard|window.fetch\s*=/);
});

// Opt in to an installed browser. This uses the actual chat server with
// scripted local replies and restricts the page to the loopback origin.
test('native paired scrolling, record focus and mobile reading order', {
  skip: !process.env.PNEUMA_UI_BROWSER,
  timeout: 45000,
}, async t => {
  const { chromium } = await import('playwright');
  const browser = await chromium.launch({ channel: process.env.PNEUMA_UI_BROWSER });
  t.after(() => browser.close());
  const text = 'Meet in the covered courtyard. ' + 'Bring a sketchbook and a pencil. '.repeat(30);
  const server = createServer({
    providers: [new MockProvider({ responses: [{ text }] })],
    recallClient: { recall: async () => ({ records: [{ id: 'example', kind: 'note', text: 'Use the covered courtyard.' }] }) },
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const url = 'http://127.0.0.1:' + server.address().port;
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  const errors = [];
  page.on('pageerror', err => errors.push(err.message));
  await page.route('**/*', route => {
    if (new URL(route.request().url()).origin === url) return route.continue();
    errors.push('Request outside the preview');
    return route.abort();
  });
  await page.goto(url);
  await page.waitForFunction(() => document.getElementById('current-model-title').textContent === 'Mock');
  for (const question of ['Where do we meet?', 'Where do we draw?']) {
    await page.locator('#stage-input').fill(question);
    await page.keyboard.press('Control+Enter');
    await page.locator('.turn:first-child:not(.busy) .conn-underline').waitFor();
    assert.equal(await page.locator('.prompt').first().textContent(), question);
  }
  assert.equal(await page.evaluate(() => localStorage.getItem('pneuma.trial.conversation')), null);
  const divider = () => page.locator('.answer').first().evaluate(node => node.getBoundingClientRect().left);
  const initial = await divider();
  assert.ok(initial > 740);
  await page.mouse.wheel(0, 450);
  await page.waitForFunction(() => document.querySelector('.answer').getBoundingClientRect().left < 410);
  assert.ok(await divider() < initial);
  for (const width of [1280, 900, 701, 390, 320]) {
    await page.setViewportSize({ width, height: 800 });
    const aligned = await page.evaluate(() => {
      if (document.documentElement.scrollWidth > innerWidth) return false;
      return [...document.querySelectorAll('.turn')].every(row => {
        const q = row.querySelector('.question').getBoundingClientRect();
        const a = row.querySelector('.answer').getBoundingClientRect();
        return innerWidth > 700 ? q.top === a.top && q.bottom === a.bottom : q.bottom === a.top;
      });
    });
    assert.ok(aligned, 'expected paired layout at ' + width);
  }
  await page.setViewportSize({ width: 1280, height: 800 });
  // Restoring a desktop grid can leave the document at its mobile scroll
  // anchor. Enter the collapsed state again before clicking its Write button.
  await page.evaluate(() => scrollTo(0, 450));
  await page.waitForFunction(() => scrollY >= 240 && !document.getElementById('compose').hidden);
  // The sticky header lives inside scroll-padding. Asking the driver to
  // scroll its button into view can itself scroll back to the composer.
  const point = await page.locator('#compose').evaluate(button => {
    const { left, top, width, height } = button.getBoundingClientRect();
    const x = left + width / 2, y = top + height / 2;
    return { x, y, visible: document.elementFromPoint(x, y) === button };
  });
  assert.ok(point.visible);
  await page.mouse.click(point.x, point.y);
  await page.waitForFunction(() => scrollY === 0 && document.getElementById('compose').hidden);
  assert.equal(await divider(), initial);
  const link = page.locator('.conn-underline').last();
  await link.focus();
  await page.keyboard.press('Enter');
  await page.waitForSelector('#sources[open] mark');
  assert.match(await page.locator('#sources mark').textContent(), /covered courtyard/);
  await page.keyboard.press('Escape');
  assert.ok(await link.evaluate(a => a === document.activeElement));
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.waitForFunction(() => document.documentElement.style.getPropertyValue('--split').includes('45.5%'));
  const fixed = await divider();
  await page.evaluate(() => scrollTo(0, 0));
  await page.waitForFunction(() => document.getElementById('compose').hidden);
  assert.equal(await divider(), fixed);
  await page.locator('#new-chat-btn').click();
  assert.equal(await page.locator('.turn').count(), 0);
  assert.deepEqual(errors, []);
});

test('a checked one-word value opens its cited prompt and precise character range', async t => {
  const { doc, send } = await client(t, () => ok({
    reply: 'Jade', cited: true, provider: 'direct',
    contextUsed: [{ kind:'prompt', id:'source-7', start:15, end:19, text:'Jade' }],
  }));
  await send('What is my badge colour?');
  assert.equal(doc.querySelector('.reply a').textContent, 'Jade');
  doc.querySelector('.reply a').click();
  assert.equal(doc.querySelector('#sources-title').textContent, 'Cited record');
  assert.equal(doc.querySelector('.rc-id').textContent, 'source-7');
  assert.match(doc.querySelector('[data-source-card]').textContent, /15–19/);
});

test('a malformed checked response is withheld instead of becoming an ordinary reply', async t => {
  const { doc, send } = await client(t, () => ok({ reply: 'Jade', cited: true, contextUsed: [] }));
  await send('What is my badge colour?');
  assert.equal(doc.querySelector('.reply'), null);
  assert.match(doc.querySelector('#toast').textContent, /Missing citation/);
});

test('recall only searches local excerpts with plain-text sources and keeps chat separate', async t => {
  const excerpt = 'Use the cedar ramp. <img src="https://example.invalid/fixture">';
  const reply = ok({
    records: [{ id: 'record-fixture', kind: 'prompt', text: excerpt }],
    reply: 'This is not a search result.',
    receipt: 'fixture-receipt',
  });
  const { doc, get, win, send, calls } = await client(t, path =>
    path === '/api/recall' ? reply : ok({ reply: 'Chat reply' }));
  await send('Chat first');
  calls.length = 0;
  get('recall-only').click();
  assert.equal(get('recall-only').getAttribute('aria-pressed'), 'true');
  assert.equal(get('model-btn').hidden, true);
  assert.equal(get('send').getAttribute('aria-label'), 'Search vault');
  assert.match(get('recall-mode-note').textContent, /Degraded mode.*4 of 17/);
  assert.equal(win.localStorage.getItem('pneuma.recall-only'), 'true');
  await send('Cedar');
  assert.deepEqual(calls, [['/api/recall', { query: 'Cedar', limit: 6 }]]);
  assert.equal(doc.querySelector('#recall-excerpts code').textContent, 'record-fixture');
  assert.equal(doc.querySelector('#recall-excerpts blockquote').textContent, excerpt);
  assert.match(get('recall-excerpts').textContent, /matches “cedar”/);
  assert.match(get('recall-status').textContent, /1 unverified excerpt/);
  assert.doesNotMatch(get('recall-results').textContent, /fixture-receipt|not a search result/);
  assert.equal(doc.querySelectorAll('#recall-excerpts img, #recall-excerpts a').length, 0);
  assert.equal(get('history').childElementCount, 1);
  get('recall-only').click();
  assert.equal(get('recall-results').hidden, true);
  assert.equal(get('stage-input').value, '');
  assert.equal(win.localStorage.getItem('pneuma.recall-only'), null);
  await send('Chat again');
  assert.equal(calls[1][0], '/api/chat');
  assert.equal(get('history').childElementCount, 2);
});

test('without providers recall distinguishes empty results from errors and keeps the query for retry', async t => {
  const notReady = { ok: false, json: async () => ({ error: 'Bridge unavailable' }) };
  const replies = [ok({ records: [] }), notReady, ok({ records: [{ text: 'No source' }] }),
    ok({ records: [{ id: 'record-demo', kind: 'prompt', text: 'Revised cedar route.' }] })];
  const { get, send, calls } = await client(t, () => replies.shift(), false, { providerResponse: ok([]) });
  assert.equal(get('recall-only').getAttribute('aria-pressed'), 'true');
  await send('   ');
  assert.equal(calls.length, 0);
  await send('Cedar');
  assert.match(get('recall-status').textContent, /No excerpts found/);
  for (let retry = 0; retry < 2; retry++) {
    get('input-form').requestSubmit();
    await settle();
    assert.match(get('recall-status').textContent, /Vault recall is unavailable/);
    assert.equal(get('stage-input').value, 'Cedar');
    assert.equal(get('recall-excerpts').childElementCount, 0);
  }
  get('input-form').requestSubmit();
  await settle();
  assert.match(get('recall-status').textContent, /1 unverified excerpt/);
  assert.deepEqual(calls.map(([path]) => path), Array(4).fill('/api/recall'));
  assert.equal(get('history').childElementCount, 0);
});

test('offline startup and network recovery leave recall selected without generating', async t => {
  const { get, win, send, calls } = await client(t, () => ok({ records: [] }), false, { offline: true });
  assert.equal(get('recall-only').getAttribute('aria-pressed'), 'true');
  win.dispatchEvent(new win.Event('online'));
  await send('Find the cedar route');
  assert.deepEqual(calls, [['/api/recall', { query: 'Find the cedar route', limit: 6 }]]);
  assert.equal(get('history').childElementCount, 0);
});

test('the wizard can finish in recall-only mode without choosing a provider', async t => {
  const updates = [];
  const state = { completed: false };
  const { get, send, calls } = await client(t, (path, body) => {
    if (path === '/api/onboarding') {
      if (body) {
        updates.push(body);
        Object.assign(state, body);
      }
      return ok({ available: true, state, providers: [] });
    }
    if (path === '/api/clients') return ok({});
    assert.equal(path, '/api/recall');
    return ok({ records: [] });
  }, false, { onboarding: true, providerResponse: ok([]) });
  assert.equal(get('onboarding').open, true);
  for (let step = 0; step < 3; step++) {
    get('ob-content').querySelector('.ob-primary').click();
    await settle();
  }
  assert.equal(get('ob-provider-next').disabled, true);
  get('ob-recall-only').click();
  await settle();
  assert.equal(get('onboarding').open, false);
  assert.equal(get('recall-only').getAttribute('aria-pressed'), 'true');
  assert.deepEqual(updates, [{ lock_enabled: false }, { completed: true }]);
  await send('Cedar');
  assert.equal(calls.at(-1)[0], '/api/recall');
  assert.ok(calls.every(([path]) => ['/api/onboarding', '/api/clients', '/api/recall'].includes(path)));
});
