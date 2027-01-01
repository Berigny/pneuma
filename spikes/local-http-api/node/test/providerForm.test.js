// Tests for the shared add-provider form.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { JSDOM } from 'jsdom';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');

test('add-provider form presets fill base URLs and submit the custom definition', async () => {
  const { createProviderForm, PRESETS } = await import(pathToFileURL(path.join(PUBLIC_DIR, 'providerForm.js')).href);
  const dom = new JSDOM('<!doctype html><html><body><div id="host"></div></body></html>', { runScripts: 'outside-only', url: 'http://localhost/' });
  const { window } = dom;
  const { document } = window;
  globalThis.document = document;
  const posts = [];
  globalThis.fetch = window.fetch = async (url, opts) => {
    posts.push({ url, body: JSON.parse(opts.body) });
    return { ok: true, status: 201, json: async () => ({ id: 'groq', label: 'Groq', kind: 'api', available: true }) };
  };

  const saved = [];
  createProviderForm(document.getElementById('host'), { onSaved: (created) => saved.push(created) });
  const form = document.querySelector('form');
  const preset = form.querySelector('select');
  assert.ok(PRESETS.some((p) => p.base_url === 'https://api.groq.com/openai/v1'));
  assert.ok(PRESETS.every((p) => !p.model || p.remote === true), 'only a remote-marked preset names a model');
  const gateway = PRESETS.find((p) => p.remote === true);
  assert.equal(gateway.model, 'free-auto', 'the gateway preset names its local combo alias, not a provider model');
  assert.ok(gateway.base_url.startsWith('http://127.0.0.1:'), 'the gateway binds a loopback address');

  const baseUrl = form.querySelector('[aria-label="Base URL"]');
  assert.equal(baseUrl.value, 'https://api.groq.com/openai/v1');
  form.querySelector('[aria-label="Model id"]').value = 'my-model-id';
  form.querySelector('[aria-label="API key"]').value = 'secret-key';
  form.dispatchEvent(new window.Event('submit', { bubbles: true, cancelable: true }));
  await new Promise((r) => setTimeout(r, 20));

  assert.equal(posts.length, 1);
  assert.equal(posts[0].url, '/api/providers/custom');
  assert.deepEqual(posts[0].body, {
    label: 'Groq',
    base_url: 'https://api.groq.com/openai/v1',
    model: 'my-model-id',
    api_key: 'secret-key',
  });
  assert.equal(saved.length, 1);
  assert.equal(saved[0].id, 'groq');
  assert.equal(form.querySelector('[aria-label="Model id"]').required, false);
  form.dispatchEvent(new window.Event('submit', { bubbles: true, cancelable: true }));
  await new Promise(r => setTimeout(r, 20));
  assert.equal(posts[1].body.library, true);
  assert.ok(!Object.hasOwn(posts[1].body, 'model'));
  assert.equal(posts[1].body.api_key, '');

  preset.value = 'http://127.0.0.1:20128/v1';
  preset.dispatchEvent(new window.Event('change'));
  assert.equal(form.querySelector('[aria-label="Model id"]').value, 'free-auto');
  assert.equal(form.querySelector('[aria-label="Forwards to remote providers"]').checked, true);
  form.dispatchEvent(new window.Event('submit', { bubbles: true, cancelable: true }));
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(posts[2].body.model, 'free-auto');
  assert.equal(posts[2].body.remote, true);
});

// Exercise the same form the desktop listener serves, including a cold reload.
test('global preferences convert displayed units and persist without a manual model', {
  skip: !process.env.PNEUMA_UI_BROWSER, timeout: 30000,
}, async t => {
  const { chromium } = await import('playwright');
  const { createServer } = await import('../src/server.js');
  const { InferencePolicy } = await import('../src/inferencePolicy.js');
  const { once } = await import('node:events');
  const policy = new InferencePolicy({ file: ':memory:' });
  const server = createServer({ providers: [], autoRouting: { policy } });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => { server.close(); policy.close(); });
  const browser = await chromium.launch({ channel: process.env.PNEUMA_UI_BROWSER, headless: true });
  t.after(() => browser.close());
  const tab = await browser.newPage({ viewport: { width: 393, height: 852 } });
  tab.setDefaultTimeout(5000);
  await tab.goto('http://127.0.0.1:' + server.address().port);
  async function open() {
    await tab.locator('#menu-btn').click();
    await tab.locator('#inference-preferences summary').click();
    await tab.waitForSelector('#inference-form fieldset:enabled');
  }
  await open();
  const monthly = tab.locator('[name="monthly"]');
  assert.equal(await monthly.inputValue(), '0');
  await monthly.fill('2.75');
  await tab.locator('[name="maxInput"]').fill('0.125');
  await tab.locator('[name="targetMs"]').fill('3.5');
  await tab.locator('[name="mode"]').selectOption('speed');
  await tab.locator('[name="privacy"]').selectOption('local-only');
  await tab.locator('[name="automatic"]').check();
  const contacts = tab.locator('[name="allowContactTokens"]');
  assert.equal(await contacts.isChecked(), false);
  await contacts.check();
  await tab.locator('#inference-form [type="submit"]').click();
  await tab.getByText('Saved.', { exact: false }).first().waitFor();
  assert.equal(policy.preferences().maxInput, 125000);
  assert.equal(policy.preferences().monthly, 2750000);
  assert.equal(policy.preferences().targetMs, 3500);
  await tab.reload();
  await open();
  assert.equal(await monthly.inputValue(), '2.75');
  assert.equal(await contacts.isChecked(), true);
  assert.equal(await tab.locator('[name="privacy"]').inputValue(), 'local-only');
  assert.equal(await tab.locator('#current-model-title').textContent(), 'Automatic');
  assert.ok(await tab.locator('#settings').evaluate(el => el.scrollWidth <= el.clientWidth));
});
