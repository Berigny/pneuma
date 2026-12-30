import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { InferencePolicy, defaultPreferences, quote } from '../src/inferencePolicy.js';

function file(t) {
  const root = mkdtempSync(join(tmpdir(), 'policy-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return join(root, 'prefs.sqlite');
}

const preferences = { ...defaultPreferences, monthly: 20, automatic: true };
const route = { providerId: 'sample', modelId: 'alpha', digest: 'd'.repeat(64),
  task: 'chat', reserve: 15, preferences, inputRate: 20, outputRate: 40, context: 256 };

test('integer tariff arithmetic rounds once, including small fractions', () => {
  assert.equal(quote(1, 1, route), 1);
  assert.equal(quote(1000000, 250000, route), 30);
  assert.equal(quote(0, 0, route), 0);
});

test('a second host cannot overspend a reservation and a restart preserves unknown charges', t => {
  const path = file(t);
  let date = Date.parse('2026-01-31T23:59:00Z');
  const open = () => new InferencePolicy({ file: path, now: () => date });
  const first = open();
  const second = open();
  assert.equal(first.preferences().monthly, 0);
  first.save(preferences);
  const id = first.reserve(route);
  assert.throws(() => second.reserve(route));
  first.close();
  second.finish(id, route, 200, undefined, false);
  second.close();
  const reopened = open();
  assert.deepEqual(reopened.preferences(), preferences);
  assert.equal(reopened.used(), 15);
  assert.equal(reopened.summary().history[0].measured, 0);
  date += 120000;
  assert.equal(reopened.used(), 0);
  const next = reopened.reserve(route);
  reopened.finish(next, route, 300, { prompt_tokens: 10, completion_tokens: 5 }, false);
  assert.equal(reopened.used(), 1);
  assert.equal(reopened.summary().history[0].measured, 1);
  reopened.close();
});

test('invalid preferences and an intervening policy change cannot grant work', () => {
  const p = new InferencePolicy({ file: ':memory:' });
  for (const invalid of [{ monthly: -1 }, { privacy: 'open' }, { mode: 'any' },
    { maxInput: 1.1 }, { automatic: 'yes' }, { allowContactTokens: 1 }, { grant: true }]) {
    assert.throws(() => p.save({ ...preferences, ...invalid }));
  }
  p.save({ ...preferences, privacy: 'local-only' });
  assert.throws(() => p.reserve(route));
  p.close();
});

test('existing settings retain their limits and default to local handling of contacts', () => {
  const policy = new InferencePolicy({ file: ':memory:' });
  const older = { ...preferences };
  delete older.allowContactTokens;
  policy.db.prepare('INSERT INTO preferences VALUES (1, ?)').run(JSON.stringify(older));
  assert.deepEqual(policy.preferences(), preferences);
  policy.close();
});
