// Scripted owner control. No past value is in the app at the first
// request. Keep every occurrence in its own session, including repeats.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { openStack } from './foundationRuntime.mjs';

const executable = await realpath(process.env.PNEUMA_VERIFIED_BRIDGE);
const directory = await realpath(process.argv[2]);
const script = join(import.meta.dirname, '..', '..', 'rare_reconfirmation.py');
const panel = JSON.parse(execFileSync(process.env.PYTHON || 'python', ['-I', '-B', script, directory],
  { encoding: 'utf8', windowsHide: true }));
assert.equal(panel.length, 200);
const temp = await realpath(tmpdir());
const stats = {};
const calls = [];
const ids = new Set();
const times = [];
const targets = new Set();
const located = new Set();
const wording = new Set();
const deadline = performance.now() + 600000;

async function local(stack, label, prompt) {
  const start = performance.now();
  const response = await fetch(stack.url + '/api/chat', {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ session_id: label, model: 'fixture-worker', prompt }),
    redirect: 'error', signal: AbortSignal.timeout(15000),
  });
  assert.equal(response.status, 200);
  const result = await response.json();
  assert.equal(result.declaration, true);
  assert.equal(result.provider, 'local');
  assert.equal(calls.length, 0);
  times.push(performance.now() - start);
  return result;
}

for (let offset = 0; offset < panel.length; offset += 20) {
  const cases = panel.slice(offset, offset + 20);
  const root = await mkdtemp(join(temp, 'rare-owner-'));
  let stack;
  try {
    stack = await openStack(executable, root, calls, deadline);
    for (const row of cases) {
      const { label, key, value, state, question, target } = row;
      targets.add(target);
      wording.add(question);
      const before = await local(stack, label, 'find memory ' + question);
      assert.deepEqual(before.contextUsed, []);
      assert.ok(!before.reply.includes(value));
      const counts = stats[state] ??= { held: 0, fresh: 0, restarted: 0, named: 0, unanswered: 0 };
      const missing = await local(stack, label, 'recall fact ' + key);
      assert.equal(missing.reply, 'No current declaration in this conversation.');
      assert.deepEqual(missing.contextUsed, []);
      assert.ok(missing.reconfirmation.includes('remember fact <key> = <value>'));
      assert.ok(!missing.reconfirmation.includes(value));
      counts.held++;
      const write = await local(stack, label, 'remember fact ' + key + ' = ' + value);
      assert.equal(write.reply, 'Saved.');
      const read = await local(stack, label, 'recall fact ' + key);
      assert.equal(read.reply, 'fact ' + key + ' = ' + value);
      assert.equal(read.contextUsed.length, 1);
      const [cite] = read.contextUsed;
      assert.equal(cite.text, value);
      for (const id of [cite.id, cite.sourceId]) {
        assert.match(id, /^sha256:[a-f0-9]{64}$/);
        assert.ok(!ids.has(id));
        ids.add(id);
      }
      row.citation = cite;
      counts.fresh++;
    }
    await stack.stop();
    stack = null;
    stack = await openStack(executable, root, calls, deadline);
    for (const { label, key, value, state, citation, question, target } of cases) {
      // The reader gets the original wording alone, before the keyed check.
      const natural = await local(stack, label, 'find memory ' + question);
      if (natural.contextUsed.length) {
        assert.deepEqual(natural.contextUsed, [citation]);
        assert.equal(natural.reply, 'fact ' + key + ' = ' + value);
        located.add(target);
        stats[state].named++;
      } else {
        assert.equal(natural.reply, 'No matching current declaration in this conversation.');
        stats[state].unanswered++;
      }
      const read = await local(stack, label, 'recall fact ' + key);
      assert.equal(read.reply, 'fact ' + key + ' = ' + value);
      assert.deepEqual(read.contextUsed, [citation]);
      stats[state].restarted++;
    }
  } finally {
    if (stack) await stack.stop();
    assert.equal(dirname(await realpath(root)), temp);
    await rm(root, { recursive: true, maxRetries: 5 });
  }
}
times.sort((a,b) => a-b);
assert.equal(targets.size, 12);
console.log(JSON.stringify({ fixture: 'scripted-owner-only', stats, wording: wording.size,
  targets: targets.size, targetsLocated: located.size, providerCalls: calls.length,
  requests: times.length, requestP95Ms: Number(times[Math.ceil(0.95*times.length)-1].toFixed(2)) }));
