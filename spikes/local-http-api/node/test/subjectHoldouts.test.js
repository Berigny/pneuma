// Independently labelled inputs. The fixture supplies the subject,
// exclusions, roles and current scope, so this does not score language parsing.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import { subjectFocus } from '../src/subjectFocus.js';

const path = new URL('../../../../development/epics/epic-94-foundation-hardening/findings/holdouts.json', import.meta.url);
const { subject_overlap: panel } = JSON.parse(readFileSync(path, 'utf8'));
const subjects = new Map(panel.subjects.map(s => [s.id, s]));
const claims = new Map(panel.claims.map(c => [c.id, c]));

function visible(id) {
  const s = subjects.get(id);
  return s && !s.closed_ancestor_ids?.length;
}

// Keep the authorised anchors fixed. Isolate the contribution of exact
// subject identity from shared modes in the six candidate seeds.
const orders = ['input', 'exact', 'overlap', 'both', 'cube'];
function evaluate({ subject_ids, exclude_subject_ids = [], candidate_ids, role_id, attribute_id }, order, seeds = []) {
  const choices = subject_ids.filter(id => !exclude_subject_ids.includes(id));
  if (choices.length !== 1 || !visible(choices[0])) return [];
  const [target] = choices;
  const allowed = id => visible(id) && !exclude_subject_ids.includes(id);
  const rows = candidate_ids.map(id => claims.get(id)).filter(row =>
    !row.state_id && allowed(row.subject_id) && (!row.role_id || allowed(row.target_id)));
  const anchors = rows.map(row => ({
    kind: row.role_id ? 'relationship' : 'fact',
    key: row.subject_id + '-' + (row.role_id ?? row.attribute_id),
    value: row.target_id ?? 'synthetic',
    record_id: row.id, source_id: row.source_id, support: 'owner-declaration',
  }));
  const modes = new Set(subjects.get(target).mode_ids);
  const overlap = row => subjects.get(row.subject_id).mode_ids.filter(m => modes.has(m)).length;
  const exact = row => Number(row.subject_id === target);
  // For root categories grid distance equals the number of modes
  // present on only one side. Keep the label identities separate.
  const distance = row => modes.size + subjects.get(row.subject_id).mode_ids.length - 2 * overlap(row);
  if (order === 'cube') rows.sort((a, b) => exact(b) - exact(a) || distance(a) - distance(b));
  // Compare within the candidate set. Equal keys retain the input order.
  if (order === 'exact') rows.sort((a, b) => exact(b) - exact(a));
  if (order === 'overlap') rows.sort((a, b) => overlap(b) - overlap(a));
  if (order === 'both') rows.sort((a, b) => exact(b) - exact(a) || overlap(b) - overlap(a));
  const ids = rows.map(row => row.id);
  const focus = order === 'raw-six'
    ? candidate_ids.slice(0, 6).filter(id => ids.includes(id))
    : ids.slice(0, 6);
  seeds.push(...focus);
  const suffix = role_id ? role_id + ' of the ' + target : target;
  const question = 'What is the ' + attribute_id + ' of the ' + suffix + '?';
  return subjectFocus(question, anchors, focus)?.rows ?? [];
}

test('independent subject controls preserve the ordered evidence chain across candidate orders', () => {
  assert.equal(panel.cases.length, 7);
  for (const q of panel.cases) {
    for (const order of orders) {
      const rows = evaluate(q, order);
      assert.deepEqual(rows.map(r => r.record_id), q.eligible_ids, q.case_id);
      assert.deepEqual(rows.slice(-1).map(r => r.record_id), q.answer_ids, q.case_id);
      assert.deepEqual(rows.map(r => r.source_id), q.citation_ids, q.case_id);
    }
  }
});

test('overlap cannot fill a missing relationship or admit an excluded subject', () => {
  const q = panel.cases.find(c => c.role_id);
  for (const order of orders) {
    for (const id of q.eligible_ids) {
      assert.deepEqual(evaluate({ ...q, candidate_ids: q.candidate_ids.filter(x => x !== id) }, order), []);
    }
    assert.deepEqual(evaluate({ ...q, exclude_subject_ids: q.subject_ids }, order), []);
  }
});

test('separate exact identity from overlap when counting supported seed positions', () => {
  const answerable = panel.cases.filter(q => q.answer_ids.length);
  const positions = orders.map(order => answerable.map(q => {
    const seeds = [];
    evaluate(q, order, seeds);
    return seeds.indexOf(q.answer_ids[0]) + 1;
  }));
  assert.deepEqual(positions, [[3, 5, 3, 1], [1, 5, 1, 1], [2, 3, 1, 1], [1, 3, 1, 1], [1, 3, 1, 1]]);
});

test('a checked relationship can reach an answer outside the original six seeds', () => {
  const q = panel.cases.find(c => c.role_id);
  const seeds = [];
  const rows = evaluate(q, 'raw-six', seeds);
  assert.ok(!seeds.includes(q.answer_ids[0]));
  assert.deepEqual(rows.map(r => r.source_id), q.citation_ids);
});
