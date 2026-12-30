// Tests for the single OpenAI-compatible inference endpoint.

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function setup(t, { reply = 'A grounded reply.' } = {}) {
  const recorded = [];
  const seen = [];
  const provider = new MockProvider({ id: 'mock', label: 'Mock', responses: [{ text: reply }] });
  provider.complete = async (_s, input) => {
    seen.push(input);
    return { text: reply, providerId: 'mock' };
  };
  const captureClient = {
    async recordTurn(req) {
      recorded.push(req);
      return { written: 'new', prompt_id: 'sha256:p1', reply_id: 'sha256:r1', reply_grade: { grade: 'thin', score: '60' } };
    },
    async endSession() { return {}; },
  };
  const recallClient = { recall: async () => ({ records: [] }) };
  const server = createServer({ providers: [provider], captureClient, recallClient });
  return { recorded, seen, server };
}

test('OpenAI-compatible completion returns the standard shape and records the turn', async (t) => {
  const { recorded, server } = setup(t);
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const res = await fetch(`${base}/v1/chat/completions`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({
      model: 'mock',
      user: 'person-1',
      messages: [
        { role: 'system', content: 'Be concise.' },
        { role: 'user', content: 'What is on file?' },
      ],
    }),
  });
  assert.equal(res.status, 200);
  const body = await res.json();
  assert.equal(body.object, 'chat.completion');
  assert.ok(body.id.startsWith('chatcmpl-'));
  assert.equal(body.model, 'mock');
  assert.equal(body.choices.length, 1);
  assert.equal(body.choices[0].message.role, 'assistant');
  assert.equal(body.choices[0].message.content, 'A grounded reply.');
  assert.equal(body.choices[0].finish_reason, 'stop');
  assert.equal(body.pneuma.record.reply_id, 'sha256:r1');
  assert.equal(recorded[0].model, 'mock');
  assert.equal(recorded[0].sessionId, 'person-1');
});

test('user field and system messages feed the same governed session pipeline', async (t) => {
  const { seen, server } = setup(t);
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  async function chat(prompt) {
    const res = await fetch(`${base}/v1/chat/completions`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ model: 'mock', user: 'person-2', messages: [{ role: 'system', content: 'Be concise.' }, { role: 'user', content: prompt }] }),
    });
    assert.equal(res.status, 200);
  }
  await chat('First question');
  await chat('Second question');

  assert.equal(seen.length, 2);
  assert.ok(seen[0].priorSummary.includes('Be concise.'), 'system text becomes prior context');
  assert.ok(seen[1].priorSummary.some((line) => line.includes('First question')), 'the same user keeps session history');
  assert.ok(seen[1].priorSummary.some((line) => line.includes('A grounded reply.')), 'the earlier reply is in context');
});

test('OpenAI-compatible endpoint rejects missing user text and streaming', async (t) => {
  const { server } = setup(t);
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const missing = await fetch(`${base}/v1/chat/completions`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ model: 'mock', messages: [{ role: 'system', content: 'Only system.' }] }),
  });
  assert.equal(missing.status, 400);
  const err = await missing.json();
  assert.equal(err.error.type, 'invalid_request_error');

  const streaming = await fetch(`${base}/v1/chat/completions`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ model: 'mock', stream: true, messages: [{ role: 'user', content: 'hi' }] }),
  });
  assert.equal(streaming.status, 400);
});
