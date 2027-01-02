import assert from 'node:assert/strict';
import { test } from 'node:test';

import { runFoundationRuntime } from '../bench/foundationRuntime.mjs';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;

test('rejects unordered, excessive and missing benchmark configuration before opening a bridge', async () => {
  for (const options of [
    { sizes: [] }, { sizes: [8, 8] }, { sizes: [32, 8] }, { sizes: [129] },
    { sizes: Array(1) }, { repeats: 0 }, { restarts: 0 }, { restarts: 6 }, { timeoutMs: 120000 },
  ]) {
    await assert.rejects(runFoundationRuntime({ bridgeExecutable: 'not-started', ...options }), TypeError);
  }
  await assert.rejects(runFoundationRuntime({ bridgeExecutable: '' }), /Supply an existing bridge/u);
});

test('real bridge reopens web chat and verifies timed capture, exact search, current declarations and silence',
  { skip: !binary, timeout: 45000 }, async () => {
    const report = await runFoundationRuntime({ bridgeExecutable: binary, sizes: [8], repeats: 2, restarts: 2, timeoutMs: 35000 });
    assert.equal(report.workload, 'application-http');
    assert.equal(report.repeats, 2);
    assert.match(report.bridgeSha256, /^[a-f0-9]{64}$/u);
    const [row] = report.rows;
    assert.equal(report.rows.length, 1);
    assert.equal(row.turns, 8);
    assert.deepEqual(row.checks, {
      captured: 10, transcriptHits: 5, declarationHits: 4, readSilence: 3, mockSilence: 1,
    });
    assert.equal(report.restarts, 2);
    assert.equal(row.restartSamples.length, 2);
    assert.equal(row.ms.restart, row.restartSamples[0].startup);
    for (const r of row.restartSamples) {
      assert.ok(Object.values(r).every(n => Number.isFinite(n) && n >= 0));
      assert.ok(r.untilExcerpt >= r.startup && r.untilExcerpt >= r.firstSearch);
    }
    assert.equal(row.ms.seedCapture.length, 8);
    assert.equal(row.ms.warmSearch.length, 2);
    assert.ok(Object.values(row.ms).flat().every(n => Number.isFinite(n) && n >= 0));
    assert.ok(row.peakBytes > 0 && row.peakBytes < 50_000_000);
  });
