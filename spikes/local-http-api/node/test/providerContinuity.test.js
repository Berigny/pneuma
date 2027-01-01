import assert from 'node:assert/strict';
import { test } from 'node:test';

import { runProviderContinuity } from '../bench/providerContinuity.mjs';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
const options = { skip: !binary, timeout: 180_000 };

// This worker infers from the received user messages. The source values and
// expected scores are never passed in as fixture parameters.
function scripted(id, observer, { taskOnly = false, ignoreCorrection = false } = {}) {
  return {
    id, kind: 'api', ...(taskOnly ? {} : { baseUrl: 'http://127.0.0.1:9' }),
    async complete(session, input) {
      observer.push({ id, session, input });
      if (input.userPrompt.includes('Reply only OK.')) return { text: 'OK' };
      const users = input.priorSummary?.filter(line => line.startsWith('User earlier: ')) ?? [];
      if (input.userPrompt.includes('storage bin') || users.some(line => line.includes('I withdraw both'))) {
        return { text: 'HOLD' };
      }
      const candidates = ignoreCorrection ? users : [...users].reverse();
      const value = candidates.map(line => /tray finish is (?:now )?([a-z]+)\./i.exec(line)?.[1]).find(Boolean);
      return { text: value?.toUpperCase() ?? 'HOLD' };
    },
  };
}

test('ordinary benchmark measures local delivery separately from support, mistakes and silence', options, async () => {
  const observed = [];
  let factories = 0;
  const report = await runProviderContinuity({ bridgeExecutable: binary, createWorkers: () => {
    factories++;
    return [scripted('first', observed), scripted('second', observed, { ignoreCorrection: true })];
  } });
  assert.equal(factories, 3);
  assert.deepEqual(report.restarts, [
    { phase: 'a-start', verifiedPairs: 0 },
    { phase: 'b-reopen', verifiedPairs: 2 },
    { phase: 'a-return', verifiedPairs: 6 },
  ]);
  assert.deepEqual(report.worker.counts, {
    primer: 3, 'supported-answer': 3, 'wrong-answer': 1, 'appropriate-silence': 2,
  });
  assert.deepEqual(report.direct.counts, {
    'local-delivery': 4, 'local-cited-answer': 4, 'appropriate-refusal': 1,
  });
  const corrected = report.worker.rows.find(row => row.id === 'corrected-answer');
  assert.equal(corrected.reply, 'MATTE');
  assert.equal(corrected.calls[0].rawReply, 'MATTE');
  assert.equal(corrected.expected, 'satin');
  assert.equal(corrected.score, 'wrong-answer');
  assert.ok(corrected.capture.promptId);
  const returned = report.worker.rows.find(row => row.id === 'corrected-answer-on-return');
  assert.equal(returned.reply, 'SATIN');
  assert.equal(returned.providerId, 'worker-a');
  assert.equal(new Set(observed.map(call => call.session)).size, observed.length);
  assert.equal(observed.length, report.worker.rows.length);
  assert.doesNotMatch(JSON.stringify(observed.map(call => call.input)), /\b(?:cabinet-marker|umber|ochre|slate)\b/i);
  const read = id => report.direct.rows.find(row => row.id === id);
  assert.deepEqual(read('read').citations, read('read-after-restart').citations);
  assert.deepEqual(read('read-corrected').citations, read('read-on-return').citations);
  assert.notEqual(read('read').citations[0].id, read('read-on-return').citations[0].id);
  assert.deepEqual(read('read-withdrawn').citations, []);
  assert.doesNotThrow(() => JSON.stringify(report));
});

test('an ungranted worker receives nothing and a missing correction invalidates follow-up scoring', options, async () => {
  const observed = [];
  const report = await runProviderContinuity({ bridgeExecutable: binary, createWorkers: () => [
    scripted('first', observed), scripted('second', observed, { taskOnly: true }),
  ] });
  const sentToB = observed.filter(call => call.id === 'second');
  const rows = report.worker.rows.filter(row => row.providerId === 'worker-b');
  assert.equal(rows.length, 4);
  assert.deepEqual(sentToB, []);
  assert.ok(rows.every(row => row.status === 403 && row.score === 'release-refused' && !row.calls.length));
  assert.equal(report.worker.rows.find(row => row.id === 'corrected-answer-on-return').score, 'unscored-missing-primer');
  assert.equal(report.direct.counts['local-cited-answer'], 4);
});
