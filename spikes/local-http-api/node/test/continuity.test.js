// E76 first proof: identity continuity across a mid-session model swap.
// Same vault and session, turn 1 with model A, turn 2 with model B. The
// identity inputs must be identical, model B must receive model A's turn as
// recalled context, and the signed capture calls must attribute each reply
// to the provider that produced it.

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

class TrackingProvider extends MockProvider {
  constructor(options) {
    super(options);
    this.inputs = [];
  }

  async complete(sessionId, input) {
    this.inputs.push(input);
    return super.complete(sessionId, input);
  }
}

test('mid-session model swap keeps identity and memory, and attributes each reply to its model', async (t) => {
  const recorded = [];
  const stored = [];
  const captureClient = {
    async recordTurn(req) {
      recorded.push(req);
      stored.push({ id: `sha256:p${recorded.length}`, kind: 'prompt', text: req.prompt, grade: null, score: null });
      stored.push({ id: `sha256:r${recorded.length}`, kind: 'turn', text: req.reply, grade: 'collapsed', score: '0' });
      return {
        written: 'new',
        prompt_id: `sha256:p${recorded.length}`,
        reply_id: `sha256:r${recorded.length}`,
        reply_grade: { grade: 'collapsed', score: '0' },
      };
    },
    async endSession() { return {}; },
  };
  const recallClient = {
    async recall(prompt, limit = 6) {
      return { query: prompt, records: stored.slice(-limit) };
    },
  };
  const identityClient = {
    async get() {
      return { name: 'Mira', purpose: 'A precise research companion.', personality: 'Calm, warm and concise.' };
    },
    async set(record) { return record; },
  };

  const modelA = new TrackingProvider({ id: 'mock-a', label: 'Model A', responses: [{ text: 'Reply from model A.' }] });
  const modelB = new TrackingProvider({ id: 'mock-b', label: 'Model B', responses: [{ text: 'Reply from model B.' }] });
  const server = createServer({
    providers: [modelA, modelB],
    captureClient,
    recallClient,
    identityClient,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  async function chat(model, prompt) {
    const res = await fetch(`${base}/api/chat`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ session_id: 'continuity-1', model, prompt }),
    });
    assert.equal(res.status, 200);
    return res.json();
  }

  const first = await chat('mock-a', 'Who are you?');
  const second = await chat('mock-b', 'What did we just talk about?');

  assert.equal(first.reply, 'Reply from model A.');
  assert.equal(second.reply, 'Reply from model B.');

  // The identity presented to each model is byte-identical.
  assert.equal(modelA.inputs.length, 1);
  assert.equal(modelB.inputs.length, 1);
  assert.equal(modelA.inputs[0].identity, modelB.inputs[0].identity);
  assert.ok(modelA.inputs[0].identity.includes('Mira'));
  assert.equal(modelA.inputs[0].posture, modelB.inputs[0].posture);
  assert.deepEqual(modelA.inputs[0].rules, modelB.inputs[0].rules);
  assert.ok(modelA.inputs[0].rules.some((r) => r.includes('Always identify yourself as Mira')));

  // Model B receives model A's turn as recalled context from the same vault.
  const context = modelB.inputs[0].authoritativeRecord.join('\n');
  assert.ok(context.includes('Who are you?'), 'turn 1 prompt is recalled for model B');
  assert.ok(context.includes('Reply from model A.'), 'turn 1 reply is recalled for model B');

  // The capture log attributes each reply to the provider that produced it.
  assert.deepEqual(recorded.map((r) => r.model), ['mock-a', 'mock-b']);
  assert.equal(recorded.length, 2);
  assert.notEqual(first.record.reply_id, second.record.reply_id);
  assert.equal(recorded[0].prompt, 'Who are you?');
  assert.equal(recorded[1].reply, 'Reply from model B.');
  assert.ok(first.record.reply_grade.grade && second.record.reply_grade.grade);
});
