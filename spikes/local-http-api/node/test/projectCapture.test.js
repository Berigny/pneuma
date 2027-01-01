import assert from 'node:assert/strict';
import { Buffer } from 'node:buffer';
import test from 'node:test';

import { decodeItems, prepareCapture } from '../src/projectCapture.js';

const commit = 'a1'.repeat(20);
const revisedAt = 'b2'.repeat(32);
const record = number => 'sha256:' + number.toString(16).padStart(64, '0');
const input = { action: 'record', kind: 'decision', text: 'Keep the narrow panel.',
  source: 'docs/design.md:17' };
const anchor = (request, index = 1) => ({
  kind: request.kind, key: request.key, value: request.value,
  record_id: record(index * 2), source_id: record(index * 2 + 1), support: 'owner-declaration',
});

test('records each project kind in its Rust lane and decodes the exact active item', () => {
  const items = [];
  for (const [kind, lane] of [['decision', 'fact'], ['conflict', 'fact'],
    ['commitment', 'commitment'], ['work', 'work']]) {
    const request = prepareCapture({ ...input, kind }, items, commit);
    assert.equal(request.operation, 'remember');
    assert.equal(request.kind, lane);
    assert.match(request.key, /^p[0-9a-f]{31}$/);
    const [item] = decodeItems([anchor(request, items.length + 1)]);
    assert.deepEqual(item, {
      id: request.key, kind, text: input.text, commit, source: input.source,
      recordId: record(items.length * 2 + 2), sourceId: record(items.length * 2 + 3),
    });
    items.push(item);
  }
  assert.equal(new Set(items.map(item => item.id)).size, items.length);
  assert.deepEqual(decodeItems([]), []);
});

test('corrects the active item by linking its current record without carrying its old value', () => {
  const request = prepareCapture(input, [], commit);
  const [before] = decodeItems([anchor(request)]);
  const text = 'Use the spare panel.';
  const source = 'Review #18';
  const correction = prepareCapture({ action: 'correct', id: before.id, text, source }, [before], revisedAt);
  assert.deepEqual(correction, {
    operation: 'correct', kind: 'fact', key: before.id,
    value: JSON.stringify({ kind: 'decision', text, commit: revisedAt, source, previous: before.recordId }),
  });
  const [after] = decodeItems([anchor(correction, 2)]);
  assert.deepEqual(after, {
    id: before.id, kind: before.kind, text, commit: revisedAt, source,
    previous: before.recordId, recordId: record(4), sourceId: record(5),
  });
  const next = prepareCapture({ action: 'correct', id: after.id, text, source }, [after], revisedAt);
  assert.equal(JSON.parse(next.value).previous, after.recordId);
});

test('without an active item there is no edit and only work or commitments can complete', () => {
  const current = ['decision', 'conflict', 'work', 'commitment'].map((kind, i) => (
    decodeItems([anchor(prepareCapture({ ...input, kind }, [], commit), i + 1)])[0]
  ));
  for (const item of current) {
    const kind = ['decision', 'conflict'].includes(item.kind) ? 'fact' : item.kind;
    assert.deepEqual(prepareCapture({ action: 'withdraw', id: item.id }, current, commit),
      { operation: 'withdraw', kind, key: item.id });
    if (item.kind === 'work' || item.kind === 'commitment') {
      assert.deepEqual(prepareCapture({ action: 'complete', id: item.id }, current, commit),
        { operation: 'complete', kind, key: item.id });
    } else {
      assert.throws(() => prepareCapture({ action: 'complete', id: item.id }, current, commit), TypeError);
    }
  }
  for (const action of ['withdraw', 'complete', 'correct']) {
    const edit = action === 'correct' ? { text: input.text, source: input.source } : {};
    assert.throws(() => prepareCapture({ action, id: current[0].id, ...edit }, [], commit), TypeError);
  }
});

test('rejects non-owner fields, malformed data and ambiguous active items', () => {
  const a = decodeItems([anchor(prepareCapture(input, [], commit))])[0];
  const getter = { ...input };
  Object.defineProperty(getter, 'text', { get() { assert.fail('must reject accessors'); } });
  for (const bad of [
    null, [], 'remember fact plate = Copper', { ...input, action: 'remember' },
    { ...input, author: 'model' }, { ...input, role: 'system' }, { ...input, commit },
    { ...input, kind: 'fact' }, { ...input, text: ' two words' }, { ...input, text: 'two\nlines' },
    { ...input, text: 'x\u202Ey' }, { ...input, [Symbol('extra')]: true }, getter,
    { action: 'correct', id: a.id, text: input.text, source: input.source, previous: a.recordId },
    { action: 'withdraw', id: a.id, text: input.text },
    { action: 'complete', id: 'project/other' },
  ]) {
    assert.throws(() => prepareCapture(bad, [a], commit), TypeError);
  }
  for (const bad of ['a'.repeat(39), 'a'.repeat(41), commit.toUpperCase(), ' ' + commit, null]) {
    assert.throws(() => prepareCapture(input, [], bad), TypeError);
  }
  for (const bad of [null, Array(1), [a, a], [{ ...a, previous: a.recordId }],
    [a, { ...a, id: 'another' }], [{ ...a, extra: true }]]) {
    assert.throws(() => prepareCapture(input, bad, commit), TypeError);
  }
});

test('bounds UTF-8 payloads and limits sources to short local references', () => {
  const fixed = Buffer.byteLength(JSON.stringify({ kind: input.kind, text: '', commit, source: input.source }));
  const room = 512 - fixed;
  const text = 'é'.repeat(Math.floor(room / 2)) + (room % 2 ? 'b' : '');
  const onLimit = prepareCapture({ ...input, text }, [], commit);
  assert.equal(Buffer.byteLength(onLimit.value), 512);
  assert.equal(decodeItems([anchor(onLimit)])[0].text, text);
  assert.throws(() => prepareCapture({ ...input, text: text + 'b' }, [], commit), TypeError);
  assert.throws(() => prepareCapture({ ...input, text: '\\'.repeat(room) }, [], commit), TypeError);

  for (const source of ['Review sheet 4', 'src/tests.js:18', 'docs\\check.md#panel', 'Revue 7']) {
    assert.equal(JSON.parse(prepareCapture({ ...input, source }, [], commit).value).source, source);
  }
  for (const source of [
    '', ' ', 'note\nchange', 'é'.repeat(81), '/outside/report', 'Read /outside/report',
    'Read Q:\\outside\\report', 'Q:secret-note', '\\\\server\\report', '~/notes.md',
    '../note', 'docs/../note', 'docs\\..\\note', 'https://example.invalid/note',
    'mailto:sample@example.invalid', 'www.example.invalid', 'token = fixture-value',
    'Bearer fixture-value', 'f'.repeat(40), 'x1-Y'.repeat(12), 'See|/outside/report',
  ]) {
    assert.throws(() => prepareCapture({ ...input, source }, [], commit), TypeError);
  }
});

test('decoding refuses the whole view for mismatched or malformed anchors and payloads', () => {
  const first = anchor(prepareCapture(input, [], commit));
  const second = anchor(prepareCapture({ ...input, kind: 'work' }, [], commit), 2);
  const payload = JSON.parse(second.value);
  const withPayload = fields => ({ ...second, value: JSON.stringify({ ...payload, ...fields }) });
  for (const bad of [
    null, [first, , second], [first, first], [first, { ...second, key: first.key }],
    [first, { ...second, record_id: first.record_id }], [first, { ...second, source_id: first.source_id }],
    [first, { ...second, support: 'model' }], [first, { ...second, kind: 'fact' }],
    [first, { ...second, key: 'X' }], [first, { ...second, source_id: 'missing' }],
    [first, { ...second, record_id: 'sha256:' + 'A'.repeat(64) }],
    [first, { ...second, value: 'x'.repeat(513) }], [first, { ...second, value: '{invalid' }],
    [first, { ...second, value: second.value.replace(/^./, '{"kind":"decision",') }],
    [first, { ...second, extra: true }], [first, withPayload({ extra: true })],
    [first, withPayload({ commit: 'abcdef' })], [first, withPayload({ text: 'bad\ntext' })],
    [first, withPayload({ source: '../outside' })], [first, withPayload({ previous: second.record_id })],
    [first, withPayload({ previous: null })], [first, withPayload({ previous: 'missing' })],
  ]) {
    assert.throws(() => decodeItems(bad), TypeError);
  }
  const formatted = { ...first, value: first.value.replace(':"decision"', ': "decision"') };
  assert.deepEqual(decodeItems([formatted]), decodeItems([first]));
  const active = decodeItems([first, second]);
  assert.deepEqual(active.map(row => row.id), [first.key, second.key]);
  active[0].text = 'A caller edit';
  assert.equal(decodeItems([first])[0].text, input.text);
});
