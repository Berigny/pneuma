import assert from 'node:assert/strict';
import test from 'node:test';

import { createProjector, projectMemory } from '../src/memoryProjection.js';

function turns(...prompts) {
  return prompts.map((prompt, index) => ({
    turn_id: 'turn-' + (index + 1),
    prompt_id: 'source-' + (index + 1),
    prompt,
  }));
}

function snapshot(history, position, overrides = {}) {
  return {
    replay_version: 'controlled-session/1',
    instance_id: 'fixture-instance',
    identity_id: 'fixture-identity',
    sponsor: 'fixture-sponsor',
    session_id: 'fixture-session',
    next_turn: 'turn-' + (history.length + 1),
    ...(position === undefined ? {} : { read_position: position }),
    turns: history,
    ...overrides,
  };
}

function compare(project, cut) {
  const result = project(cut);
  const full = projectMemory(cut.turns);
  assert.deepEqual(result, full);
  assert.equal(JSON.stringify(result), JSON.stringify(full));
  return result;
}

test('incremental projection matches full replay through corrections, withdrawals and completion', () => {
  const project = createProjector();
  const history = turns(
    'remember fact lamp = Copper',
    'remember work jig = Repair edge',
    'remember commitment jig = Return the jig',
    'remember fact lamp = Brass',
    'correct fact lamp = Steel',
    'withdraw fact lamp',
    'remember fact lamp = Copper',
    'correct fact lamp = Gold',
    'complete work jig',
    'complete commitment jig',
    'correct work jig = Reopen',
    'remember commitment jig = Return tomorrow',
    'recall open',
  );
  for (let length = 0; length <= history.length; length++) {
    // The opaque positions have no chronological sort order.
    const cut = snapshot(history.slice(0, length), 'cut-' + (500 - length));
    compare(project, cut);
    compare(project, cut);
  }
  assert.deepEqual(compare(project, snapshot(history, 'other-cut')), [
    { kind: 'fact', key: 'lamp', value: 'Gold', sourceId: 'source-8' },
  ]);
});

test('forks and shortened histories reconstruct even when a position or source ID is reused', () => {
  const project = createProjector();
  const base = turns('remember fact lamp = Copper', 'withdraw fact lamp');
  const fork = turns('remember fact lamp = Steel', 'recall fact lamp');

  compare(project, snapshot(base, 'shared-position'));
  compare(project, snapshot(fork, 'shared-position'));
  compare(project, snapshot(base, 'original-position'));
  compare(project, snapshot(fork, 'fork-position'));
  compare(project, snapshot(base.slice(0, 1), 'shorter-position'));

  const rewired = structuredClone(base);
  rewired[0].prompt_id = 'another-source';
  rewired[1].prompt = 'recall fact lamp';
  compare(project, snapshot(rewired, 'rewired-position'));
  compare(project, snapshot(base.concat({
    turn_id: 'turn-3', prompt_id: 'source-3', prompt: 'correct fact lamp = Quartz',
  }), 'extension-of-original'));
});

test('scope and identity version changes and unpositioned cuts match a cold fold', () => {
  const project = createProjector();
  const a = turns('remember work jig = Set plate', 'complete work jig');
  const b = turns('remember work jig = Replace plate', 'recall open');
  compare(project, snapshot(a, 'initial'));
  for (const field of ['instance_id', 'identity_id', 'sponsor', 'session_id']) {
    compare(project, snapshot(b, 'initial', { [field]: 'different-' + field }));
    compare(project, snapshot(a, 'initial'));
  }
  compare(project, snapshot(b));
  compare(project, snapshot(b.concat({
    turn_id: 'turn-3', prompt_id: 'source-3', prompt: 'correct work jig = Check plate',
  }), 'positioned'));
  compare(createProjector(), snapshot(a, 'initial'));
});

test('invalid snapshots, prefixes and deltas fail closed before any result is returned', () => {
  const project = createProjector();
  const rows = turns('remember fact lamp = Copper', 'correct fact lamp = Steel', 'recall fact lamp');
  compare(project, snapshot(rows.slice(0, 1), 'known'));
  for (const bad of [
    null, [],
    snapshot(rows, 'next', { next_turn: 'turn-03' }),
    snapshot(rows, 'next', { sponsor: 'bad\nsponsor' }),
    snapshot(rows, 'next', { session_id: '' }),
    snapshot(rows, 'next', { read_position: 15 }),
    snapshot(rows, 'next', { replay_version: 'unknown/1' }),
    snapshot(rows, 'next', { user_turns: rows }),
    snapshot([, rows[1]], 'next'),
    snapshot([{ ...rows[0], turn_id: 'turn-01' }, rows[1]], 'next'),
    snapshot([{ ...rows[0], prompt: 'free text' }, rows[1]], 'next'),
    snapshot([{ ...rows[0], role: 'assistant' }, rows[1]], 'next'),
    snapshot([rows[0], { ...rows[1], prompt_id: rows[0].prompt_id }], 'next'),
    snapshot([rows[0], rows[1], { ...rows[2], prompt: 'free text' }], 'next'),
  ]) {
    // Re-establish a valid prefix before each bad read.
    compare(project, snapshot(rows.slice(0, 1), 'known'));
    assert.throws(() => project(bad), {
      name: 'TypeError', message: 'Invalid verified memory history',
    });
  }
  compare(project, snapshot(rows, 'valid'));
});

test('outputs and later caller mutations cannot alter cached results', () => {
  const project = createProjector();
  const rows = turns('remember fact lamp = Copper', 'recall fact lamp');
  const cut = snapshot(rows, 'position');
  const first = compare(project, cut);
  first[0].value = 'Changed by caller';
  first[0].sourceId = 'outside-source';
  first.push({ value: 'Invented' });
  const second = compare(project, cut);
  assert.equal(second[0].value, 'Copper');

  rows[0].prompt = 'remember fact lamp = Amber';
  const rebuilt = compare(project, snapshot(rows, 'updated'));
  assert.equal(rebuilt[0].value, 'Amber');
  assert.equal(second[0].value, 'Copper');
});
