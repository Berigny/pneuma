import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { subjectFocus } from '../src/subjectFocus.js';

const hash = text => 'sha256:' + createHash('sha256').update(text).digest('hex');

function anchor(kind, key, value) {
  const label = [kind, key, value].join('/');
  return {
    kind, key, value, support: 'owner-declaration',
    record_id: hash('record/' + label), source_id: hash('source/' + label),
  };
}

const link = (key, value) => anchor('relationship', key, value);
const fact = (key, value) => anchor('fact', key, value);
const ids = (...rows) => rows.map(row => row.record_id);
const hold = reason => ({ rows: [], reason });

test('answers the named object and its holder separately using original checked rows', () => {
  const holder = link('badge-holder', 'Iris');
  const iris = fact('iris-colour', 'blue');
  const badge = fact('badge-colour', 'red');
  const distractor = fact('poster-colour', 'Badge');
  const anchors = [iris, distractor, badge, holder];
  const focus = ids(distractor, badge, holder);
  const own = subjectFocus('What colour is the badge?', anchors, focus);
  const related = subjectFocus('find memory What colour is the Badge holder?', anchors, focus);
  assert.equal(own.reason, 'resolved');
  assert.deepEqual(own.rows, [badge]);
  assert.equal(related.reason, 'resolved');
  assert.deepEqual(related.rows, [holder, iris]);
  assert.strictEqual(related.rows[0], holder);
  assert.strictEqual(related.rows[1], iris);
  assert.deepEqual(subjectFocus("What is the badge holder's colour?", anchors, focus), related);
});

test('a posting can seed only the current, exact named starting slot', () => {
  const holder = link('badge-holder', 'iris');
  const iris = fact('iris-colour', 'blue');
  const badge = fact('badge-colour', 'red');
  const mention = fact('sign-text', 'badge holder');
  const anchors = [holder, iris, badge, mention];
  const query = 'What is the colour of the holder of the badge?';
  assert.deepEqual(subjectFocus(query, anchors, ids(badge, iris, mention)), hold('missing-seed'));
  assert.deepEqual(subjectFocus(query, anchors, [holder.source_id]), hold('missing-seed'));
  assert.deepEqual(subjectFocus('What colour is the badge?', anchors, ids(mention, holder)), hold('missing-seed'));
  assert.deepEqual(subjectFocus(query, anchors, []), hold('missing-seed'));
  assert.deepEqual(subjectFocus(query, anchors, [hash('stale link')]), hold('missing-seed'));
});

test('nested links resolve in citation order and keep exact scoped names apart', () => {
  const north = link('north-badge-holder', 'iris');
  const south = link('south-badge-holder', 'astra');
  const owner = link('iris-owner', 'juno');
  const otherOwner = link('astra-owner', 'dove');
  const juno = fact('juno-colour', 'silver');
  const dove = fact('dove-colour', 'violet');
  const anchors = [otherOwner, dove, south, juno, owner, north];
  const query = 'What is the colour of the owner of the holder of the north-badge?';
  const all = subjectFocus(query, anchors, ids(...anchors));
  assert.deepEqual(all.rows, [north, owner, juno]);
  assert.deepEqual(subjectFocus(query, anchors, ids(north)), all);
  assert.deepEqual(subjectFocus(query, anchors, ids(south, otherOwner, dove)), hold('missing-seed'));
  assert.deepEqual(subjectFocus('What colour is the holder of the badge in the north hall?', anchors, ids(north)),
    hold('unsupported-scope'));
});

test('ambiguous relationships and facts block even when focus includes only one branch', () => {
  const iris = link('badge-holder', 'iris');
  const nova = link('badge-holder', 'nova');
  const blue = fact('iris-colour', 'blue');
  const red = fact('iris-colour', 'red');
  const query = 'What colour is the badge holder?';
  assert.deepEqual(subjectFocus(query, [nova, iris, blue], ids(iris)), hold('ambiguous-link'));
  assert.deepEqual(subjectFocus(query, [iris, red, blue], ids(iris, blue)), hold('ambiguous-attribute'));
});

test('shorthand refuses a competing literal subject but explicit relationship syntax still resolves', () => {
  const iris = link('badge-holder', 'iris');
  const blue = fact('iris-colour', 'blue');
  const physical = fact('badge-holder-colour', 'grey');
  const anchors = [blue, iris, physical];
  assert.deepEqual(subjectFocus('What colour is the badge holder?', anchors, ids(iris)), hold('ambiguous-subject'));
  assert.deepEqual(subjectFocus('What colour is the badge-holder?', anchors, ids(physical)).rows, [physical]);
  assert.deepEqual(subjectFocus('What colour is the holder of the badge?', anchors, ids(iris)).rows, [iris, blue]);
});

test('deleted or untyped links and terminal facts cannot be replaced by nearby anchors', () => {
  const holder = link('badge-holder', 'iris');
  const factNamedHolder = fact('badge-holder', 'iris');
  const unverified = { ...holder, support: 'assistant-reply' };
  const blue = fact('iris-colour', 'blue');
  const wrongKind = link('iris-colour', 'blue');
  const badge = fact('badge-colour', 'red');
  const query = 'What is the colour of the holder of the badge?';
  assert.deepEqual(subjectFocus(query, [factNamedHolder, unverified, blue, badge], ids(holder, factNamedHolder, badge)),
    hold('missing-link'));
  assert.deepEqual(subjectFocus(query, [holder, wrongKind, badge], ids(holder, wrongKind)), hold('missing-attribute'));
  assert.deepEqual(subjectFocus(query, [holder, { ...blue, source_id: '' }], ids(holder, blue)),
    hold('invalid-attribute'));
  assert.deepEqual(subjectFocus(query, [{ ...holder, key: ['badge-holder'] }, blue], ids(holder)),
    hold('missing-link'));
});

test('refuses cycles, non-name targets and reused record IDs without returning a partial chain', () => {
  const holder = link('badge-holder', 'iris');
  const loop = link('iris-owner', 'badge');
  const self = link('badge-holder', 'Badge');
  const nonName = link('badge-holder', 'Iris or Nova');
  const badge = fact('badge-colour', 'red');
  const iris = fact('iris-colour', 'blue');
  const holderColour = 'What colour is the badge holder?';
  assert.deepEqual(subjectFocus('What is the colour of the owner of the holder of the badge?',
    [holder, loop, badge], ids(holder)), hold('cycle'));
  assert.deepEqual(subjectFocus(holderColour, [self, badge], ids(self)), hold('cycle'));
  assert.deepEqual(subjectFocus(holderColour, [nonName, iris], ids(nonName)), hold('invalid-link'));
  assert.deepEqual(subjectFocus(holderColour, [holder, { ...iris, record_id: holder.record_id }], ids(holder)),
    hold('invalid-link'));
});

test('leaves ordinary searches alone and refuses unsupported or deep scopes in recognised questions', () => {
  assert.equal(subjectFocus('find memory badge holder', [], []), null);
  assert.equal(subjectFocus('repair instructions', [], []), null);
  assert.deepEqual(subjectFocus('What colour is the holder of the owner of the manager of the keeper of the holder of the badge?',
    [], []), hold('too-deep'));
  assert.deepEqual(subjectFocus('What colour is it?', [], []), hold('unsupported-scope'));
  assert.deepEqual(subjectFocus('What colour is the badge holder and the lanyard?', [], []), hold('unsupported-scope'));
  const colourRole = link('badge-colour', 'ivory');
  const holderAttribute = fact('ivory-holder', 'sample');
  assert.deepEqual(subjectFocus("What is the colour of the badge's holder?",
    [colourRole, holderAttribute], ids(colourRole)), hold('unsupported-scope'));
});

test('a correction requires the current link ID and cannot revive the old target', () => {
  const oldLink = link('badge-holder', 'iris');
  const currentLink = link('badge-holder', 'lark');
  const oldValue = fact('iris-colour', 'blue');
  const currentValue = fact('lark-colour', 'white');
  const anchors = [currentLink, oldValue, currentValue];
  const query = 'What colour is the badge holder?';
  assert.deepEqual(subjectFocus(query, anchors, ids(oldLink, oldValue)), hold('missing-seed'));
  assert.deepEqual(subjectFocus(query, anchors, ids(currentLink)).rows, [currentLink, currentValue]);
});

test('personal questions require an exact, active, unique slot independent of domain', () => {
  const rule = fact('bindery-standard', 'Fold to A5');
  const ink = anchor('preference', 'writing-ink', 'blue');
  const other = fact('writing-ink', 'red');
  const rows = [rule, ink];
  assert.deepEqual(subjectFocus('What is my bindery standard?', rows, ids(rule, ink)).rows, [rule]);
  assert.deepEqual(subjectFocus('What writing ink do I use?', rows, ids(ink)).rows, [ink]);
  assert.deepEqual(subjectFocus('What is my writing ink?', [...rows, other], ids(ink)).rows, []);
  assert.deepEqual(subjectFocus('What is my writing ink?', rows, ids(rule)).rows, []);
  assert.deepEqual(subjectFocus('What is my ink?', rows, ids(ink)).rows, []);
});
