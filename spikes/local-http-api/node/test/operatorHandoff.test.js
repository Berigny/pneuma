import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { cases } from '../bench/handoffCases.mjs';
import { runOperatorCase } from '../bench/operatorHandoff.mjs';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
test('operator handoff scores corrected and closed work after a fresh process', { skip: !bridge, timeout: 120000 }, async t => {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'operator-test-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const scenario = cases[0];
  let note;
  const rows = new Map();
  t.mock.method(console, 'error', (index, kind, source) => {
    if (Number.isInteger(index)) rows.set(source, String(index));
    if (typeof index === 'string' && index.endsWith('HANDOFF.md')) note = index;
  });
  const pending = ['issue 117', 'issue 116', 'issue 119'];
  const edits = scenario.events.filter(e => e.text);
  const ask = async label => {
    if (label === 'Source reference') return edits[0].source;
    if (label === 'Statement') return edits.shift().text;
    if (label === 'Item number') return rows.get(pending.shift());
    if (label.startsWith('Save this edit.')) await writeFile(note, scenario.markdown);
    return '';
  };
  for (const arm of ['markdown', 'project']) {
    const result = await runOperatorCase(root, arm, scenario, bridge, ask);
    assert.equal(result.intervals.length, 8);
    assert.equal(result.resume.action, 'correct');
    assert.equal(result.resume.missedCommitments, 0);
    assert.equal(result.resume.unexpectedCommitments, 0);
    assert.doesNotMatch(JSON.stringify(result), /issue 117|duplicate fixture/);
  }
});
