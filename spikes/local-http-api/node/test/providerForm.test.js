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
  assert.ok(PRESETS.every((p) => !p.model), 'presets never hardcode model ids');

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
});
