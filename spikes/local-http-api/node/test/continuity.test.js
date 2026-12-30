// E85 first proof: identity continuity across a mid-session model swap.
// Same vault and session, turn 1 with model A, turn 2 with model B. The
// identity inputs must be identical, model B must receive model A's turn as
// recalled context, and the signed capture calls must attribute each reply
// to the provider that produced it.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { createServer as createHttpServer } from 'node:http';

import { CaptureClient } from '../src/captureClient.js';
import { RecallClient } from '../src/recallClient.js';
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


async function withLoopback(server, run) {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  try {
    return await run('http://127.0.0.1:' + server.address().port);
  } finally {
    await new Promise(resolve => server.close(resolve));
  }
}

async function withSyntheticBridge(run) {
  const writes = [];
  const records = [];
  const recalls = [];
  const ended = [];
  const excluded = new Set();
  const server = createHttpServer(async (req, res) => {
    const chunks = [];
    for await (const chunk of req) chunks.push(chunk);
    const body = JSON.parse(Buffer.concat(chunks).toString('utf8'));
    res.setHeader('content-type', 'application/json');

    if (req.url === '/record-turn') {
      writes.push(body);
      const prompt_id = 'fixture-prompt-' + writes.length;
      const reply_id = 'fixture-reply-' + writes.length;
      records.push(
        { id: prompt_id, kind: 'prompt', text: body.prompt, grade: null, score: null },
        { id: reply_id, kind: 'turn', text: body.reply, grade: null, score: null },
      );
      res.end(JSON.stringify({ written: 'new', prompt_id, reply_id }));
    } else if (req.url === '/recall') {
      recalls.push(body);
      // The fixture selects by text and can withhold a captured source.
      const hits = records.filter(row => !excluded.has(row.id) && row.text.includes(body.query));
      res.end(JSON.stringify({ records: hits.slice(-body.limit) }));
    } else if (req.url === '/end-session') {
      ended.push(body.session_id);
      res.end(JSON.stringify({ written: 'new' }));
    } else {
      res.writeHead(404);
      res.end(JSON.stringify({ error: 'unknown fixture route' }));
    }
  });
  return withLoopback(server, url => run({
    writes, recalls, records, ended, excluded,
    captureClient: new CaptureClient(url), recallClient: new RecallClient(url),
  }));
}

function acknowledgement(worker) {
  return 'Acknowledged by ' + worker + '.';
}

function summary(prompt, worker) {
  return ['User earlier: ' + prompt, 'Assistant earlier: ' + acknowledgement(worker)];
}

async function withChat(bridge, run, options = {}) {
  const makeProvider = id => new TrackingProvider({ id, label: id, responses: [{ text: acknowledgement(id) }] });
  const a = makeProvider('fixture-a');
  const b = makeProvider('fixture-b');
  const server = createServer({
    providers: [a, b], captureClient: bridge.captureClient, recallClient: bridge.recallClient, ...options,
  });
  return withLoopback(server, url => {
    async function post(path, body) {
      const response = await fetch(url + path, {
        method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body),
        signal: AbortSignal.timeout(5000),
      });
      const result = await response.json();
      assert.equal(response.status, 200, JSON.stringify(result));
      return result;
    }
    return run({ a, b, post, chat: (session_id, model, prompt) => post('/api/chat', { session_id, model, prompt }) });
  });
}

test('interleaved provider switches keep recent histories separate across session end', async () => {
  await withSyntheticBridge(bridge => withChat(bridge, async ({ a, b, chat, post }) => {
    const firstA = 'Open the canopy card.';
    const firstB = 'Open the awning form.';
    const nextA = 'Add a hinge note.';
    const nextB = 'Add a fabric note.';

    assert.equal((await chat('canopy', a.id, firstA)).provider, a.id);
    assert.equal((await chat('awning', b.id, firstB)).provider, b.id);
    assert.equal((await chat('canopy', b.id, nextA)).provider, b.id);
    assert.equal((await chat('awning', a.id, nextB)).provider, a.id);
    assert.deepEqual(a.inputs.map(input => input.priorSummary), [[], summary(firstB, b.id)]);
    assert.deepEqual(b.inputs.map(input => input.priorSummary), [[], summary(firstA, a.id)]);

    const end = await post('/api/session/end', { session_id: 'canopy' });
    assert.equal(end.ended, true);
    await chat('canopy', a.id, 'Open a blank card.');
    await chat('awning', b.id, 'File the current form.');
    assert.deepEqual(a.inputs[2].priorSummary, []);
    assert.deepEqual(b.inputs[2].priorSummary, [...summary(firstB, b.id), ...summary(nextB, a.id)]);
    assert.deepEqual(bridge.ended, ['canopy']);
    assert.deepEqual(bridge.writes.map(({ session_id, turn_id, model }) => [session_id, turn_id, model]), [
      ['canopy', 'turn-1', a.id], ['awning', 'turn-1', b.id],
      ['canopy', 'turn-2', b.id], ['awning', 'turn-2', a.id],
      ['canopy', 'turn-1', a.id], ['awning', 'turn-3', b.id],
    ]);
    assert.deepEqual(bridge.writes.map(row => row.reply), [a, b, b, a, a, b].map(worker => acknowledgement(worker.id)));
  }));
});

test('a cold chat server keeps matching recall, loses its transcript and resets ordinary numbering', async () => {
  await withSyntheticBridge(async bridge => {
    const first = 'The workshop envelope carries thistlemark.';
    const later = 'The flap folds inward.';
    let firstId;
    await withChat(bridge, async ({ a, b, chat }) => {
      const saved = await chat('envelope', a.id, first);
      firstId = saved.record.prompt_id;
      await chat('envelope', b.id, later);
      assert.deepEqual(b.inputs[0].priorSummary, summary(first, a.id));
    });

    // The bridge stays up while the server and both providers are fresh.
    await withChat(bridge, async ({ b, chat }) => {
      const result = await chat('envelope', b.id, 'thistlemark');
      assert.deepEqual(result.contextUsed, [bridge.records[0]]);
      assert.equal(result.contextUsed[0].id, firstId);
      assert.deepEqual(b.inputs[0].authoritativeRecord, ['prompt ' + firstId.slice(0, 14) + '…: ' + first]);
      assert.deepEqual(b.inputs[0].priorSummary, []);
      assert.deepEqual(bridge.recalls.at(-1), { query: 'thistlemark', limit: 6 });
      // Observe the attempted key on the wire. The stand-in accepts every write.
      assert.deepEqual(bridge.writes.map(row => [row.turn_id, row.model]), [
        ['turn-1', 'fixture-a'], ['turn-2', b.id], ['turn-1', b.id],
      ]);
    });
  });
});

test('warm recent history can carry a source omitted by recall', async () => {
  const original = 'The latchmark is Copper.';
  const correction = 'Correction: the latchmark is Zinc.';
  for (const includeRecent of [true, false]) {
    await withSyntheticBridge(bridge => withChat(bridge, async ({ a, b, chat }) => {
      const saved = await chat('latch', a.id, original);
      const revised = await chat('latch', b.id, correction);
      bridge.excluded.add(saved.record.prompt_id);
      const result = await chat('latch', a.id, 'latchmark');

      assert.deepEqual(result.contextUsed, [bridge.records[2]]);
      assert.equal(result.contextUsed[0].id, revised.record.prompt_id);
      const input = a.inputs[1];
      assert.deepEqual(input.authoritativeRecord, ['prompt ' + revised.record.prompt_id.slice(0, 14) + '…: ' + correction]);
      assert.deepEqual(input.priorSummary, includeRecent ? [...summary(original, a.id), ...summary(correction, b.id)] : []);
    }, { includeRecent }));
  }
});
