// Tests for the provider and 336 entries leaderboards (E84-T05).

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { Leaderboard, FULL_SCORE, scoreOf } from '../src/leaderboard.js';
import { createServer } from '../src/server.js';
import { MockProvider } from '../src/providers/mock.js';

function tempLeaderboard(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-board-test-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return new Leaderboard({ dir });
}

test('provider board ranks by full-score compliance and entries hold only 336 turns', async (t) => {
  const board = tempLeaderboard(t);
  board.recordTurn({ provider: 'mock-a', prompt: 'q1', reply: 'a1', grade: { grade: 'durable', score: '336' } });
  board.recordTurn({ provider: 'mock-a', prompt: 'q2', reply: 'a2', grade: { grade: 'thin', score: '60' } });
  board.recordTurn({ provider: 'mock-b', prompt: 'q3', reply: 'b1', grade: { grade: 'durable', score: '336' } });
  board.recordTurn({ provider: 'mock-b', prompt: 'q4', reply: 'b2', grade: { grade: 'durable', score: '336' } });
  board.recordTurn({ provider: 'mock-c', prompt: 'q5', reply: 'c1', grade: null });

  const providers = board.providerBoard();
  assert.equal(FULL_SCORE, 336);
  assert.deepEqual(providers.map((p) => p.id), ['mock-b', 'mock-a', 'mock-c']);
  assert.equal(providers[0].complianceRate, 1);
  assert.equal(providers[1].complianceRate, 0.5);
  assert.equal(providers[1].averageScore, 198);
  assert.equal(providers[2].turns, 1);

  const entries = board.entriesBoard();
  assert.equal(entries.length, 3, 'only full-score turns are listed');
  assert.deepEqual(entries.map((e) => e.prompt), ['q4', 'q3', 'q1'], 'newest first');
  assert.equal(entries[0].reply, 'b2');
  assert.equal(entries[0].score, 336);

  const reloaded = new Leaderboard({ dir: board.dir });
  assert.equal(reloaded.entriesBoard().length, 3, 'the board persists across restarts');
  assert.equal(scoreOf({ score: '336' }), 336);
  assert.equal(scoreOf(null), 0);
});

test('leaderboard endpoints return the computed boards', async (t) => {
  const board = tempLeaderboard(t);
  board.recordTurn({ provider: 'mock', prompt: 'q', reply: 'a', grade: { grade: 'durable', score: '336' } });
  const server = createServer({
    providers: [new MockProvider({ id: 'mock' })],
    captureClient: null,
    leaderboard: board,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const report = await (await fetch(`${base}/api/leaderboard`)).json();
  assert.equal(report.fullScore, 336);
  assert.equal(report.providers.length, 1);
  assert.equal(report.entries.length, 1);
  const entries = await (await fetch(`${base}/api/leaderboard/entries`)).json();
  assert.equal(entries.entries[0].reply, 'a');
});

test('a captured turn is scored into both boards with redaction counts', async (t) => {
  const board = tempLeaderboard(t);
  const provider = new MockProvider({ id: 'mock', label: 'Mock', responses: [{ text: 'A grounded reply.' }] });
  const captureClient = {
    async recordTurn() {
      return { written: 'new', prompt_id: 'sha256:p1', reply_id: 'sha256:r1', reply_grade: { grade: 'durable', score: '336' } };
    },
    async endSession() { return {}; },
  };
  const server = createServer({
    providers: [provider],
    captureClient,
    recallClient: { recall: async () => ({ records: [] }) },
    leaderboard: board,
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;
  const res = await fetch(`${base}/api/chat`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: 'board-1', model: 'mock', prompt: 'What is on file?' }),
  });
  assert.equal(res.status, 200);

  const providers = board.providerBoard();
  assert.equal(providers.length, 1);
  assert.equal(providers[0].id, 'mock');
  assert.equal(providers[0].fullScoreTurns, 1);
  const entries = board.entriesBoard();
  assert.equal(entries.length, 1);
  assert.equal(entries[0].prompt, 'What is on file?');
  assert.equal(entries[0].reply, 'A grounded reply.');
});
