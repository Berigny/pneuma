import assert from 'node:assert/strict';
import test from 'node:test';

import { cases } from '../bench/handoffCases.mjs';

const SLUG = /^[a-z][a-z0-9-]{0,31}$/u;
const SOURCE = /^(?:ADR-[1-9][0-9]*|issue [1-9][0-9]*)$/u;
const KINDS = ['decision', 'work', 'commitment'];

function finalItems(events) {
  const slots = new Map();
  for (const event of events) {
    const { action, slot, kind, text, source } = event;
    assert.match(slot, SLUG);
    if (action === 'record' || action === 'correct') {
      assert.equal(typeof text, 'string');
      assert.ok(text.length > 0 && text === text.trim() && !/[\p{Cc}\p{Zl}\p{Zp}]/u.test(text));
      assert.match(source, SOURCE);
    }
    if (action === 'record') {
      assert.deepEqual(Object.keys(event).sort(), ['action', 'kind', 'slot', 'source', 'text']);
      assert.ok(KINDS.includes(kind));
      assert.ok(!slots.has(slot));
      slots.set(slot, { kind, text, source });
      continue;
    }
    const current = slots.get(slot);
    assert.ok(current && current.kind !== 'decision');
    if (action === 'correct') {
      assert.deepEqual(Object.keys(event).sort(), ['action', 'slot', 'source', 'text']);
      assert.notEqual(text, current.text);
      assert.notEqual(source, current.source);
      slots.set(slot, { kind: current.kind, text, source });
    } else {
      assert.ok(action === 'withdraw' || action === 'complete');
      assert.deepEqual(Object.keys(event).sort(), ['action', 'slot']);
      slots.set(slot, null);
    }
  }
  return [...slots.values()].filter(Boolean);
}

test('four independent case shapes include corrections, withdrawals and completed work', () => {
  assert.equal(cases.length, 4);
  assert.equal(new Set(cases.map(({ id }) => id)).size, cases.length);
  for (const { id, events, expected, markdown } of cases) {
    assert.match(id, SLUG);
    assert.ok(Array.isArray(events));
    assert.equal(typeof markdown, 'string');
    assert.deepEqual(Object.keys(expected).sort(), ['commitments', 'decision']);
    const actionSet = new Set(events.map(({ action }) => action));
    assert.deepEqual([...actionSet].sort(), ['complete', 'correct', 'record', 'withdraw']);
    assert.equal(events.filter(({ action, kind }) => action === 'record' && kind === 'decision').length, 1);
    finalItems(events);
  }
});

test('literal answer keys match the last active version of every slot', () => {
  const totals = [];
  for (const { id, events, expected } of cases) {
    const active = finalItems(events);
    const decisions = active.filter(({ kind }) => kind === 'decision');
    const open = active.filter(({ kind }) => kind !== 'decision');
    assert.equal(decisions.length, 1, id);
    assert.equal(decisions[0].text, expected.decision, id);
    assert.deepEqual(open.map(({ text }) => text), expected.commitments, id);
    totals.push(open.length);
  }
  assert.deepEqual(totals.sort(), [0, 1, 2, 3]);
});

test('maintained Markdown keeps each current item and source with no superseded rows', () => {
  for (const { id, events, markdown } of cases) {
    const active = finalItems(events);
    const lines = markdown.split('\n');
    assert.equal(lines.length, active.length * 2, id);
    const checked = new Set();
    for (let i = 0; i < lines.length; i += 2) {
      const [, kind, text] = /^- (decision|work|commitment): (.+)$/u.exec(lines[i]) ?? [];
      const [, source] = /^ {2}Source (.+)$/u.exec(lines[i + 1]) ?? [];
      assert.match(source, SOURCE, id);
      const match = active.find(({ kind: k, text: t, source: s }) => k === kind && t === text && s === source);
      assert.ok(match && !checked.has(match), id);
      checked.add(match);
    }
  }
});
