import assert from 'node:assert/strict';
import { Buffer } from 'node:buffer';
import test from 'node:test';

import { projectBrief, projectMarkdown } from '../src/projectResume.js';

const HEAD = 'a'.repeat(40);
const OLDER = 'b'.repeat(64);
const ref = (c) => 'sha256:' + c.repeat(64);
const size = (value) => Buffer.byteLength(value, 'utf8');
const options = (extra = {}) => ({ commit: HEAD, staleIds: [], maxBytes: 10_000, ...extra });
const backtick = String.fromCharCode(96);

function item(id, kind, extra = {}) {
  return {
    id, kind, text: 'Review the sample panels.', commit: OLDER,
    source: 'docs/review.md § 2', recordId: ref('c'), sourceId: ref('d'), ...extra,
  };
}

test('brief groups and sorts complete items deterministically and is for local review only', () => {
  const decisions = [item('border', 'decision', { previous: ref('e') }), item('colour', 'decision')];
  const open = [item('frame', 'work'), item('return', 'commitment')];
  const conflicts = [item('uncertain', 'conflict', { text: 'The two plans disagree.' })];
  const scrambled = [open[1], conflicts[0], decisions[1], open[0], decisions[0]];
  const before = structuredClone(scrambled);
  for (const row of scrambled) Object.freeze(row);
  Object.freeze(scrambled);
  const brief = projectBrief(scrambled, options());
  assert.deepEqual(brief, {
    version: 'project-brief/1',
    commit: HEAD,
    release: 'local-only',
    inference: false,
    sourceStatus: 'link-only',
    decisions, open, conflicts,
    omitted: { invalid: 0, duplicate: 0, stale: 0, budget: 0 },
  });
  assert.deepEqual(scrambled, before);
  assert.notEqual(brief.decisions[0], decisions[0]);
  assert.equal(JSON.stringify(brief), JSON.stringify(projectBrief(scrambled.toReversed(), options())));
});

test('only the host ancestry result makes a source stale across all classes', () => {
  const active = item('keep', 'decision');
  const brief = projectBrief([
    active,
    item('old-decision', 'decision', { commit: HEAD, text: 'Withhold stale decision.' }),
    item('old-work', 'work', { text: 'Withhold stale work.' }),
    item('old-conflict', 'conflict', { text: 'Withhold stale conflict.' }),
  ], options({ staleIds: ['old-work', 'old-work', 'old-decision', 'old-conflict', 'unmatched'] }));
  assert.deepEqual(brief.decisions, [active]);
  assert.deepEqual(brief.open, []);
  assert.deepEqual(brief.conflicts, []);
  assert.deepEqual(brief.omitted, { invalid: 0, duplicate: 0, stale: 3, budget: 0 });
  assert.doesNotMatch(JSON.stringify(brief), /old-work|old-decision|old-conflict|Withhold/);
  assert.match(projectMarkdown(brief, 1000), /stale 3/);
});

test('malformed and competing rows are withheld without exposing values', () => {
  const getter = item('getter', 'decision');
  Object.defineProperty(getter, 'text', { get() { assert.fail('accessor ran'); } });
  const brief = projectBrief([
    item('duplicate', 'decision', { text: 'First ambiguous value.' }),
    item('duplicate', 'commitment', { text: 'Second ambiguous value.' }),
    item('one-shape', 'decision', { text: 'Malformed twin cannot make this unique.' }),
    { id: 'one-shape' },
    item('closed', 'work', { status: 'withdrawn', text: 'Suppressed value.' }),
    item('broken', 'decision', { previous: ref('c') }),
    item('bad-source-id', 'decision', { sourceId: ref('g') }),
    item('bad-commit', 'decision', { commit: HEAD + '\n' }),
    item('bad-id\n', 'decision'),
    item('bad-kind', 'turn'),
    item('bad-text', 'decision', { text: 'Display override\u202e' }),
    getter,
    null,
    item('valid', 'work'),
  ], options());
  assert.deepEqual(brief.open, [item('valid', 'work')]);
  assert.deepEqual(brief.decisions, []);
  assert.deepEqual(brief.omitted, { invalid: 10, duplicate: 3, stale: 0, budget: 0 });
  assert.doesNotMatch(JSON.stringify(brief), /ambiguous|Malformed twin|Suppressed value|"id":"duplicate"/u);
});

test('source references accept short human labels and suppress obvious external or sensitive content', () => {
  const refused = [
    'https://example.invalid/private',
    '[read this](https://example.invalid)',
    '//example.invalid/shared',
    'file:private',
    'www.example.invalid',
    'reviewer@example.invalid',
    '/outside/worktree',
    'report at C:\\outside\\worktree',
    'report at ~/outside',
    'docs/../../outside',
    'docs/..\\outside',
    'docs/%2e%2e/outside',
    'file ' + backtick + '/outside/folder' + backtick,
    'token: synthetic value',
    'Bearer synthetic-value',
    'x'.repeat(40),
    'Reference\nsecond line',
    'référence '.repeat(30).trim(),
  ];
  const input = refused.map((source, i) => item('bad-' + i, 'decision', { source }));
  const ok = item('safe', 'decision', { source: 'src/a.js:42 or review note #7' });
  const brief = projectBrief([...input, ok], options());
  assert.deepEqual(brief.decisions, [ok]);
  assert.equal(brief.omitted.invalid, refused.length);
  assert.equal(brief.omitted.budget, 0);
});

test('the JSON limit counts whole items, escaping, multibyte text and every metadata byte', () => {
  const small = item('small', 'decision', { text: 'Café 👩‍👧 "note" \\ next.' });
  const huge = item('first', 'decision', { text: '👁'.repeat(600) });
  const one = projectBrief([small], options());
  const cap = size(JSON.stringify(one));
  assert.deepEqual(projectBrief([small], options({ maxBytes: cap })), one);
  const smaller = projectBrief([small], options({ maxBytes: cap - 1 }));
  assert.deepEqual(smaller.decisions, []);
  assert.equal(smaller.omitted.budget, 1);
  const mixed = projectBrief([huge, small], options({ maxBytes: cap }));
  assert.deepEqual(mixed.decisions, [small]);
  assert.equal(mixed.omitted.budget, 1);
  assert.ok(size(JSON.stringify(mixed)) <= cap);

  const lots = Array.from({ length: 13 }, (_, i) => item('long-' + i, 'conflict', { text: huge.text }));
  const limited = projectBrief(lots, options({ maxBytes: cap }));
  assert.equal(limited.omitted.budget, 13);
  assert.ok(size(JSON.stringify(limited)) <= cap);
  const empty = projectBrief([], options());
  assert.throws(() => projectBrief([], options({ maxBytes: size(JSON.stringify(empty)) - 1 })), RangeError);
});

test('rejects malformed brief options and limits', () => {
  assert.throws(() => projectBrief(null, options()), TypeError);
  assert.throws(() => projectBrief([], null), TypeError);
  assert.throws(() => projectBrief([], options({ commit: 'A'.repeat(40) })), TypeError);
  assert.throws(() => projectBrief([], options({ staleIds: null })), TypeError);
  assert.throws(() => projectBrief([], options({ staleIds: ['bad\n'] })), TypeError);
  for (const maxBytes of [-1, 1.5, NaN, Infinity, '1000']) {
    assert.throws(() => projectBrief([], options({ maxBytes })), RangeError);
  }
});

test('Markdown quotes hostile text without creating new blocks or upgrading a conflict', () => {
  const hostile = '[caption](https://example.invalid) ![image](https://example.invalid/img)\n'
    + '## Fake heading\n' + backtick.repeat(4) + '<img src=x>' + backtick.repeat(3);
  const brief = projectBrief([
    item('panel', 'decision', { text: hostile }),
    item('carry', 'commitment', { text: 'Pack the wedge.' }),
    item('doubt', 'conflict', { text: 'Which drawing applies?' }),
  ], options());
  const md = projectMarkdown(brief, 5000);
  const headers = md.split('\n').filter((line) => line.startsWith('#'));
  assert.deepEqual(headers, [
    '# Project handoff', '## Decisions', '## Open work and commitments', '## Unresolved conflicts',
  ]);
  assert.ok(md.includes(backtick.repeat(5) + ' ' + hostile.replaceAll('\n', ' ↵ ')
    + ' ' + backtick.repeat(5)));
  assert.match(md, /Source references have no independent verification/);
  assert.match(md, /Unresolved conflicts[\s\S]*Which drawing applies\?/);
  assert.doesNotMatch(md.split('## Unresolved conflicts')[0], /Which drawing applies\?/);
});

test('Markdown budget drops whole rows and headings with accurate omission counts', () => {
  const small = item('short', 'work', { text: 'Ångström 🪵 ready.' });
  const huge = item('first', 'decision', { text: 'OverflowCanary'.repeat(200) });
  const shortText = projectMarkdown(projectBrief([small], options()), 10_000);
  const cap = size(shortText);
  const result = projectMarkdown(projectBrief([small, huge], options()), cap);
  assert.ok(size(result) <= cap);
  assert.match(result, /Ångström 🪵 ready\./);
  assert.match(result, /Omitted from Markdown — 1/);
  assert.doesNotMatch(result, /OverflowCanary|## Decisions/);
  for (const bound of [0, 8, 52, 200, cap - 1, cap, cap + 1]) {
    assert.ok(size(projectMarkdown(projectBrief([huge, small], options()), bound)) <= bound);
  }
});

test('Markdown refuses malformed local briefs and misplaced or duplicated rows', () => {
  const brief = projectBrief([item('phase-one', 'decision')], options());
  assert.throws(() => projectMarkdown({}, 1000), TypeError);
  assert.throws(() => projectMarkdown({ ...brief, release: 'external' }, 1000), TypeError);
  assert.throws(() => projectMarkdown({ ...brief, inference: true }, 1000), TypeError);
  assert.throws(() => projectMarkdown({ ...brief, conflict: [], conflicts: brief.decisions }, 1000), TypeError);
  assert.throws(() => projectMarkdown({ ...brief, decisions: [...brief.decisions, ...brief.decisions] }, 1000), TypeError);
  assert.throws(() => projectMarkdown({ ...brief, omitted: { ...brief.omitted, stale: '2' } }, 1000), TypeError);
});

test('incremental byte accounting agrees with whole-document packing across digit boundaries', () => {
  const rows = Array.from({ length: 104 }, (_, i) =>
    item('entry-' + String(i).padStart(3, '0'), ['decision', 'work', 'conflict'][i % 3],
      { text: 'A quoted "sample"\t' + '雪'.repeat(i % 9 + 1) }));
  const full = projectBrief(rows, options({ maxBytes: 65536 }));
  for (const limit of [512, 1024, 2048, size(JSON.stringify(full)) - 4096, size(JSON.stringify(full)) - 1, size(JSON.stringify(full))]) {
    const expected = { ...full, decisions: [], open: [], conflicts: [],
      omitted: { ...full.omitted, budget: rows.length } };
    for (const group of ['decisions', 'open', 'conflicts']) {
      for (const row of full[group]) {
        expected[group].push(row);
        expected.omitted.budget--;
        if (size(JSON.stringify(expected)) > limit) {
          expected[group].pop();
          expected.omitted.budget++;
        }
      }
    }
    assert.deepEqual(projectBrief(rows, options({ maxBytes: limit })), expected);
  }
});
