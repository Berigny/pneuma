import assert from 'node:assert/strict';
import test from 'node:test';

import { parseCommand, projectMemory } from '../src/memoryProjection.js';

function turns(...prompts) {
  return prompts.map((prompt, index) => ({
    turn_id: 'turn-' + (index + 1),
    prompt_id: 'source-' + (index + 1),
    prompt,
  }));
}

test('literal commands and the action limits for each class', () => {
  for (const kind of ['fact', 'preference', 'relationship', 'work', 'commitment']) {
    for (const action of ['remember', 'correct']) {
      assert.deepEqual(parseCommand(action + ' ' + kind + ' lamps = Bay  Three'),
        { action, kind, key: 'lamps', value: 'Bay  Three' });
    }
    for (const action of ['withdraw', 'recall']) {
      assert.deepEqual(parseCommand(action + ' ' + kind + ' lamps'),
        { action, kind, key: 'lamps' });
    }
    const work = kind === 'work' || kind === 'commitment';
    for (const action of ['complete', 'draft']) {
      assert.deepEqual(parseCommand(action + ' ' + kind + ' lamps'),
        work ? { action, kind, key: 'lamps' } : null);
    }
    assert.deepEqual(parseCommand('summarise ' + kind + ' lamps'),
      work ? null : { action: 'summarise', kind, key: 'lamps' });
  }
  assert.deepEqual(parseCommand('recall open'), { action: 'open' });
  const largestKey = 'a' + '2-'.repeat(15) + 'z';
  assert.equal(parseCommand('recall fact ' + largestKey).key, largestKey);
});

test('refuses free text, alternate syntax, unsafe characters and malformed keys', () => {
  for (const text of [
    null, 0, {}, '',
    'Please remember fact lamps = Blue', 'Remember fact lamps = Blue',
    'remember facts lamps = Blue', 'remember fact', 'remember fact lamps=Blue',
    'remember fact lamps = ', 'remember fact lamps =  Blue', 'remember fact lamps = Blue ',
    'remember  fact lamps = Blue', 'recall fact lamps = Blue', 'correct fact lamps',
    ' recall open', 'recall open ', 'recall open = Blue', 'recall fact lamps\n',
    'recall fact -lamps', 'recall fact lamps_', 'recall fact 2lamps', 'recall fact Lamps',
    'recall fact lámp', 'recall fact ' + 'a'.repeat(33),
    'remember fact lamps = Blue\r\nrecall open', 'remember fact lamps = Blue\u0085Amber',
    'remember fact lamps = Blue\u2028Amber', 'remember fact lamps = Blue\u2029Amber',
    'remember fact lamps = Blue\u0000Amber', 'remember fact lamps = Blue\ud800',
    'draft work lamps = Provide more text', 'summarize fact lamps',
  ]) {
    assert.equal(parseCommand(text), null, JSON.stringify(text));
  }
});

test('applies the 512-byte UTF-8 limit without changing or truncating values', () => {
  const value = 'á'.repeat(254) + '🟠';
  assert.deepEqual(parseCommand('remember fact badge = ' + value), {
    action: 'remember', kind: 'fact', key: 'badge', value,
  });
  assert.equal(parseCommand('remember fact badge = ' + value + 'x'), null);
  assert.equal(parseCommand('correct fact badge = ' + 'a'.repeat(512)).value.length, 512);
  assert.equal(parseCommand('correct fact badge = ' + 'a'.repeat(513)), null);
  assert.equal(parseCommand('remember fact wording = Panel = Left').value, 'Panel = Left');
});

test('all classes retain exact values and their own source when they share a key', () => {
  const history = turns(
    'remember fact lantern = Two panels',
    'remember preference lantern = Warm shade',
    'remember relationship lantern = Stage partner',
    'remember work lantern = Fit bracket',
    'remember commitment lantern = Return stencil',
    'remember fact constructor = Plain key',
  );
  assert.deepEqual(projectMemory(history), [
    { kind: 'fact', key: 'lantern', value: 'Two panels', sourceId: 'source-1' },
    { kind: 'preference', key: 'lantern', value: 'Warm shade', sourceId: 'source-2' },
    { kind: 'relationship', key: 'lantern', value: 'Stage partner', sourceId: 'source-3' },
    { kind: 'work', key: 'lantern', value: 'Fit bracket', sourceId: 'source-4' },
    { kind: 'commitment', key: 'lantern', value: 'Return stencil', sourceId: 'source-5' },
    { kind: 'fact', key: 'constructor', value: 'Plain key', sourceId: 'source-6' },
  ]);
});

test('repetition leaves the original source and cannot resolve conflict', () => {
  const history = turns(
    'remember fact slot = Blue',
    'remember fact slot = Blue',
    'remember fact slot = Teal',
    'remember fact slot = Teal',
    'remember fact slot = Blue',
    'remember preference slot = Teal',
    'correct fact slot = Green',
    'remember fact slot = Teal',
  );
  const independent = { kind: 'preference', key: 'slot', value: 'Teal', sourceId: 'source-6' };
  assert.deepEqual(projectMemory(history.slice(0, 2)),
    [{ kind: 'fact', key: 'slot', value: 'Blue', sourceId: 'source-1' }]);
  assert.deepEqual(projectMemory(history.slice(0, 5)), []);
  assert.deepEqual(projectMemory(history.slice(0, 6)), [independent]);
  assert.deepEqual(projectMemory(history.slice(0, 7)),
    [{ kind: 'fact', key: 'slot', value: 'Green', sourceId: 'source-7' }, independent]);
  assert.deepEqual(projectMemory(history), [independent]);
});

test('a withdrawal blocks ordinary remembering and requires a fresh correction', () => {
  const history = turns(
    'remember relationship dock = Workshop partner',
    'withdraw relationship dock',
    'remember relationship dock = Workshop partner',
    'remember relationship dock = Bench partner',
    'recall relationship dock',
    'correct relationship dock = Bench partner',
    'correct relationship unseen = Another partner',
  );
  for (const size of [2, 3, 4, 5]) {
    assert.deepEqual(projectMemory(history.slice(0, size)), []);
  }
  assert.deepEqual(projectMemory(history),
    [{ kind: 'relationship', key: 'dock', value: 'Bench partner', sourceId: 'source-6' }]);
});

test('completed work and commitments cannot be reopened by other commands', () => {
  const history = turns(
    'remember work relay = Fit the cover',
    'remember commitment relay = Deliver the cover',
    'remember fact relay = Panel Three',
    'remember work stencil = Count the spare sheets',
    'complete work relay',
    'remember work relay = Fit a different cover',
    'withdraw work relay',
    'correct work relay = Move the cover',
    'complete commitment relay',
    'correct commitment relay = Store the cover',
    'recall open',
    'draft work stencil',
  );
  assert.deepEqual(projectMemory(history.slice(0, 8)).map(({ kind }) => kind),
    ['commitment', 'fact', 'work']);
  assert.deepEqual(projectMemory(history), [
    { kind: 'fact', key: 'relay', value: 'Panel Three', sourceId: 'source-3' },
    { kind: 'work', key: 'stencil', value: 'Count the spare sheets', sourceId: 'source-4' },
  ]);
});

test('withdrawal and completion of an absent key still suppress later remembering', () => {
  assert.deepEqual(projectMemory(turns(
    'withdraw fact hidden',
    'remember fact hidden = Amber',
    'withdraw fact hidden',
    'correct fact hidden = Zinc',
    'complete commitment made',
    'remember commitment made = Bring the panel',
  )), []);
});

test('reads and worker requests never produce a new source', () => {
  const history = turns(
    'remember fact meter = Dry Bell',
    'recall fact meter',
    'summarise fact meter',
    'draft commitment unknown',
    'recall open',
  );
  for (const row of history) Object.freeze(row);
  Object.freeze(history);
  const projected = projectMemory(history);
  assert.deepEqual(projected, [{ kind: 'fact', key: 'meter', value: 'Dry Bell', sourceId: 'source-1' }]);
  projected[0].value = 'Changed outside the replay';
  assert.equal(projectMemory(history)[0].value, 'Dry Bell');
  assert.deepEqual(projectMemory([]), []);
});

test('refuses the entire projection for holes, unbound sources or any malformed prompt', () => {
  const [one, two] = turns('remember fact lamp = Ochre', 'recall fact lamp');
  const malformed = [
    null, { turns: [one, two] }, [undefined], [null], new Array(1),
    [one, , two], [two], [two, one], [one, one],
    [one, { ...two, turn_id: 'turn-02' }],
    [one, { ...two, turn_id: 'turn-3' }],
    [one, { ...two, prompt_id: one.prompt_id }],
    [one, { ...two, prompt_id: '' }],
    [one, { ...two, prompt_id: 42 }],
    [one, { ...two, prompt_id: 'bad reference' }],
    [one, { turn_id: 'turn-2', prompt: 'recall fact lamp' }],
    [one, { ...two, prompt: null }],
    [one, { ...two, prompt: 'Some free text' }],
    [one, { ...two, prompt: 'remember fact lamp = Teal\nrecall open' }],
    [one, { ...two, role: 'assistant', prompt: 'correct fact lamp = Purple' }],
    [one, Object.create(two)],
  ];
  for (const history of malformed) {
    assert.throws(() => projectMemory(history), {
      name: 'TypeError', message: 'Invalid verified memory history',
    });
  }
});
