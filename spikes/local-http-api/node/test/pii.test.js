// Tests for PII pseudonymisation and rebuild at the provider boundary (E84-T04).

import { assertPrivate } from './privateFile.js';
import { test } from 'node:test';
import { once } from 'node:events';
import { Worker } from 'node:worker_threads';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { PiiVault } from '../src/pii.js';
import { RedactingProvider } from '../src/redactingProvider.js';
import { MockProvider } from '../src/providers/mock.js';
import { createServer } from '../src/server.js';

test('simultaneous first opens agree without exposing a partial key', async (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pii-first-open-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const url = new URL('../src/pii.js', import.meta.url).href;
  const code = `
    import { parentPort, workerData } from 'node:worker_threads';
    import { PiiVault } from '${url}';
    parentPort.once('message', () => {
      const vault = new PiiVault({ dir: workerData });
      parentPort.postMessage(vault.tokenize('same@example.org').text);
    });
    parentPort.postMessage('ready');
  `;
  const workers = Array.from({ length: 3 }, () =>
    new Worker(new URL('data:text/javascript,' + encodeURIComponent(code)), { workerData: dir }));
  t.after(async () => Promise.all(workers.map(w => w.terminate())));
  await Promise.all(workers.map(w => once(w, 'message')));
  const tokens = await Promise.all(workers.map(async w => {
    const result = once(w, 'message');
    w.postMessage('open');
    return (await result)[0];
  }));
  assert.equal(new Set(tokens).size, 1);
  assert.match(tokens[0], /^\[PII-EMAIL-/);
  assert.deepEqual(fs.readdirSync(dir), ['pii.key']);
});

function tempVault(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-pii-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return new PiiVault({ dir });
}

test('tokenization is deterministic, keyed and permissioned', async (t) => {
  const vault = tempVault(t);
  const first = vault.tokenize('alice@example.com');
  const second = vault.tokenize('alice@example.com');
  assert.equal(first.text, second.text, 'same value gives the same token across turns');
  assert.ok(first.text.includes('[PII-EMAIL-'));
  assert.ok(!first.text.includes('alice@example.com'));
  assert.notEqual(vault.tokenize('bob@example.com').text, first.text);

  vault.restore(first.text);
  assertPrivate(vault.keyPath);
  assertPrivate(vault.mapPath);
});

test('roundtrip restores originals and keeps unmatched tokens redacted', async (t) => {
  const vault = tempVault(t);
  const { text } = vault.tokenize('Email alice@example.com or call +61 400 123 456.');
  assert.ok(!text.includes('alice@example.com'));
  const restored = vault.restore(text + ' and [PII-EMAIL-ffffffff]');
  assert.ok(restored.text.includes('alice@example.com'));
  assert.ok(restored.text.includes('[PII-EMAIL-ffffffff]'), 'unknown token stays redacted');
  assert.equal(restored.unmatched.length, 1);
});

test('registered terms are pseudonymised like detected classes', async (t) => {
  const vault = tempVault(t);
  vault.registerTerm('North Quay', 'place');
  const { text, counts } = vault.tokenize('Meet at North Quay tomorrow.');
  assert.ok(!text.includes('North Quay'));
  assert.ok(text.includes('[PII-PLACE-'));
  assert.equal(counts.place, 1);
  assert.ok(vault.restore(text).text.includes('North Quay'));
});

test('RedactingProvider hides PII from the inner provider and restores its reply', async (t) => {
  const vault = tempVault(t);
  const inner = new MockProvider({ id: 'external-api', label: 'External', responses: [] });
  inner.kind = 'api';
  const seen = [];
  inner.complete = async (_session, input) => {
    seen.push(input);
    return { text: `Response to: ${input.userPrompt}`, providerId: inner.id };
  };
  const provider = new RedactingProvider(inner, { vault });
  const result = await provider.complete('s1', {
    userPrompt: 'Email alice@example.com about the ledger',
    rules: ['Reply to alice@example.com only.'],
  });
  const wire = JSON.stringify(seen[0]);
  assert.ok(!wire.includes('alice@example.com'), 'no PII reaches the provider in any field');
  assert.ok(wire.includes('[PII-EMAIL-'));
  assert.ok(result.text.includes('alice@example.com'), 'reply is rebuilt locally');
  assert.ok(result.pii.redacted.email >= 2);
  assert.equal(result.pii.unmatched, 0);
});

test('server redacts external providers end to end and bypasses local ones', async (t) => {
  const vault = tempVault(t);
  const seenExternal = [];
  const seenLocal = [];
  const external = new MockProvider({ id: 'external-api', label: 'External', responses: [] });
  external.kind = 'api';
  external.complete = async (_s, input) => {
    seenExternal.push(input);
    return { text: `Response to: ${input.userPrompt}`, providerId: 'external-api' };
  };
  const local = new MockProvider({ id: 'mock', label: 'Mock', responses: [] });
  local.complete = async (_s, input) => {
    seenLocal.push(input);
    return { text: `Response to: ${input.userPrompt}`, providerId: 'mock' };
  };
  const recorded = [];
  const captureClient = {
    async recordTurn(req) {
      recorded.push(req);
      return { written: 'new', prompt_id: 'sha256:p1', reply_id: 'sha256:r1', reply_grade: { grade: 'collapsed' } };
    },
    async endSession() { return {}; },
  };
  const recallClient = {
    async recall(prompt) {
      return { query: prompt, records: [{ id: 'sha256:old1', kind: 'turn', grade: 'thin', score: '60', text: 'Earlier note for alice@example.com' }] };
    },
  };
  const server = createServer({
    providers: [external, local],
    captureClient,
    recallClient,
    identityClient: { get: async () => ({ name: 'Mira', purpose: 'Test', personality: 'Calm' }) },
    piiVault: vault,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  async function chat(model) {
    const res = await fetch(`${base}/api/chat`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ session_id: 'pii-1', model, prompt: 'Email alice@example.com about the ledger' }),
    });
    assert.equal(res.status, 200);
    return res.json();
  }

  const externalReply = await chat('external-api');
  const wire = JSON.stringify(seenExternal[0]);
  assert.ok(!wire.includes('alice@example.com'), 'prompt, rules and recalled context are all redacted');
  assert.ok(wire.includes('[PII-EMAIL-'));
  assert.ok(externalReply.reply.includes('alice@example.com'), 'UI reply is rebuilt');
  assert.ok(recorded[0].reply.includes('alice@example.com'), 'ledger keeps the original text');
  assert.ok(externalReply.pii.redacted.email >= 2);

  await chat('mock');
  assert.ok(JSON.stringify(seenLocal[0]).includes('alice@example.com'), 'local provider is not redacted');
});

test('only values in this attempt can be rebuilt, including in nested retry feedback', async () => {
  const vault = new PiiVault({ dir: null });
  vault.registerTerm('North Quay', 'place');
  vault.registerTerm('Unused place', 'place');
  const seen = [];
  const worker = new RedactingProvider({ id: 'remote', kind: 'api', async complete(_, state) {
    seen.push(state);
    return { text: [state.userPrompt, seen[0].userPrompt].join(' / ') };
  } }, { vault });
  const prompt = 'visitor@example.org';
  await worker.complete('one', { userPrompt: prompt });
  const result = await worker.complete('one', { userPrompt: prompt,
    retryFeedback: { draft: 'North Quay', issues: ['+61 400 123 456'] } });
  assert.notEqual(seen[0].userPrompt, seen[1].userPrompt);
  assert.doesNotMatch(JSON.stringify(seen), /visitor|North Quay|400 123/);
  assert.equal(result.text, prompt + ' / ' + seen[0].userPrompt);
  assert.deepEqual(result.pii, { restored: 1, unmatched: 1, redacted: { email: 1, phone: 1, place: 1 } });
  assert.equal(vault.map.size, 0);
  const request = vault.forRequest();
  request.registerTerm('Contact visitor@example.org');
  const masked = request.tokenize('Contact visitor@example.org');
  assert.deepEqual(masked.counts, { protected: 1 });
  assert.equal(request.map.size, 1);
  assert.equal(request.restore(masked.text).text, 'Contact visitor@example.org');
});

test('compact phone numbers and explicit secret assignments are masked separately', () => {
  const vault = new PiiVault({ dir: null });
  const sample = 'Reach +61400000000, password=example';
  const masked = vault.tokenize(sample);
  assert.deepEqual(masked.counts, { phone: 1, secret: 1 });
  assert.doesNotMatch(masked.text, /61400000000|example/);
  assert.equal(vault.restore(masked.text).text, sample);
});
