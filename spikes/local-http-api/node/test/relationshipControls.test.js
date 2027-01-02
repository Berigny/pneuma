import assert from 'node:assert/strict';
import test from 'node:test';

import { subjectFocus } from '../src/subjectFocus.js';

function declaration(kind, key, value, record_id, source_id, support = 'owner-declaration') {
  return Object.freeze({ kind, key, value, record_id, source_id, support });
}

const badge = declaration('fact', 'badge-colour', 'umber', 'r-card-colour', 's-card-catalogue');
const holder = declaration('relationship', 'badge-holder', 'iris', 'r-card-holder', 's-issue-desk');
const iris = declaration('fact', 'iris-colour', 'teal', 'r-iris-colour', 's-palette-board');
const owner = declaration('relationship', 'iris-owner', 'lark', 'r-iris-owner', 's-loan-form');
const lark = declaration('fact', 'lark-colour', 'violet', 'r-lark-colour', 's-exhibit-plan');
const rival = declaration('fact', 'quay-colour', 'coral', 'r-quay-colour', 's-harbour-map');
const staleHolder = declaration('relationship', 'badge-holder', 'quay', 'r-prior-holder', 's-prior-loan');
const rivalHolder = declaration('relationship', 'badge-holder', 'quay', 'r-rival-holder', 's-desk-copy');
const paint = declaration('fact', 'iris-finish', 'matte', 'r-iris-finish', 's-paint-sample');
const preference = declaration('preference', 'iris-colour', 'silver', 'r-paint-choice', 's-paint-choice');
const report = declaration('fact', 'iris-colour', 'ochre', 'r-later-guess', 's-tour-reply', 'assistant-reply');
const press = declaration('fact', 'press-colour', 'black', 'r-press-colour', 's-print-room');
const noise = [rival, paint, press, report, preference];
const current = [press, lark, report, iris, rival, owner, preference, badge, paint, holder];

const caseList = [
  {
    name: 'direct badge colour cites the badge entry only',
    query: 'What colour is the badge?',
    anchors: current,
    focus: ['r-press-colour', 'r-iris-colour', 'r-card-colour'],
    citations: [['r-card-colour', 's-card-catalogue', 'umber']],
  },
  {
    name: 'holder colour cites the first relationship and its target fact',
    query: 'What colour is the badge holder?',
    anchors: current,
    focus: ['r-quay-colour', 'r-card-holder'],
    citations: [['r-card-holder', 's-issue-desk', 'iris'], ['r-iris-colour', 's-palette-board', 'teal']],
  },
  {
    name: 'nested owner colour cites both relationships in walk order',
    query: 'What is the colour of the owner of the holder of the badge?',
    anchors: current,
    focus: ['r-iris-owner', 'r-card-holder', 'r-press-colour'],
    citations: [
      ['r-card-holder', 's-issue-desk', 'iris'],
      ['r-iris-owner', 's-loan-form', 'lark'],
      ['r-lark-colour', 's-exhibit-plan', 'violet'],
    ],
  },
  {
    name: 'direct fact needs its record ID even when its source ID and a colour match are present',
    query: 'What colour is the badge?',
    anchors: current,
    focus: ['s-card-catalogue', 'r-iris-colour'],
    reason: 'missing-seed',
  },
  {
    name: 'a downstream relationship and facts cannot seed a nested walk',
    query: 'What is the colour of the owner of the holder of the badge?',
    anchors: current,
    focus: ['s-issue-desk', 'r-iris-owner', 'r-lark-colour'],
    reason: 'missing-seed',
  },
  {
    name: 'two declared badge holders require silence even if only one is focused',
    query: 'What colour is the badge holder?',
    anchors: [...current, rivalHolder],
    focus: ['r-card-holder'],
    reason: 'ambiguous-link',
  },
  {
    name: 'two declared terminal colours require silence even if one is focused',
    query: 'What colour is the badge holder?',
    anchors: [...current, declaration('fact', 'iris-colour', 'plum', 'r-rival-colour', 's-paint-copy')],
    focus: ['r-card-holder', 'r-iris-colour'],
    reason: 'ambiguous-attribute',
  },
  {
    name: 'the shorthand cannot choose between a named badge-holder and a relationship',
    query: 'What colour is the badge holder?',
    anchors: [...current, declaration('fact', 'badge-holder-colour', 'tan', 'r-holder-object', 's-object-list')],
    focus: ['r-card-holder', 'r-holder-object'],
    reason: 'ambiguous-subject',
  },
  {
    name: 'a nested cycle returns no intermediate relationship or badge fact',
    query: 'What is the colour of the owner of the holder of the badge?',
    anchors: [badge, holder, iris, ...noise,
      declaration('relationship', 'iris-owner', 'badge', 'r-cyclic-owner', 's-loop-form')],
    focus: ['r-card-holder', 'r-card-colour'],
    reason: 'cycle',
  },
  {
    name: 'an absent attribute cannot be supplied by a bystander, style preference, or reply',
    query: 'What colour is the badge holder?',
    anchors: [badge, holder, owner, lark, ...noise],
    focus: ['r-card-holder', 'r-quay-colour', 'r-later-guess', 'r-paint-choice', 'r-iris-finish'],
    reason: 'missing-attribute',
  },
  {
    name: 'a held relationship cannot cite a target fact after that fact leaves the current anchors',
    query: 'What colour is the badge holder?',
    anchors: [staleHolder, press, iris],
    focus: ['r-prior-holder', 'r-quay-colour'],
    reason: 'missing-attribute',
  },
  {
    name: 'a replaced relationship ID cannot seed a new target',
    query: 'What colour is the badge holder?',
    anchors: [holder, iris, press],
    focus: ['r-prior-holder', 'r-quay-colour', 'r-iris-colour'],
    reason: 'missing-seed',
  },
  {
    name: 'a current relationship seeds the new target after the old target is removed',
    query: 'What colour is the badge holder?',
    anchors: [holder, iris, press],
    focus: ['r-prior-holder', 'r-quay-colour', 'r-card-holder'],
    citations: [['r-card-holder', 's-issue-desk', 'iris'], ['r-iris-colour', 's-palette-board', 'teal']],
  },
  {
    name: 'unrelated printer colour comes only from the print-room declaration',
    query: 'What colour is the press?',
    anchors: current,
    focus: ['r-card-colour', 'r-press-colour', 'r-iris-colour'],
    citations: [['r-press-colour', 's-print-room', 'black']],
  },
  {
    name: 'an unrecognised lookup leaves exact-search fallback available',
    query: 'find memory print-room ink',
    anchors: current,
    focus: ['r-press-colour'],
    fallback: true,
  },
];

for (const { name, query, anchors, focus, citations, reason, fallback } of caseList) {
  test(name, () => {
    for (const [rows, seeds] of [[anchors, focus], [anchors.toReversed(), focus.toReversed()]]) {
      const result = subjectFocus(query, Object.freeze(rows), Object.freeze(seeds));
      if (fallback) {
        assert.equal(result, null);
      } else if (reason) {
        assert.deepEqual(result, { rows: [], reason });
      } else {
        assert.equal(result.reason, 'resolved');
        assert.deepEqual(result.rows.map(({ record_id, source_id, value }) =>
          [record_id, source_id, value]), citations);
      }
    }
  });
}
