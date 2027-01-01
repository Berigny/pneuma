import assert from 'node:assert/strict';
import test from 'node:test';
import { proposeDeclaration } from '../src/interpretDeclaration.js';

test('extracts one current claim from explicit first-person declarations', () => {
  const examples = [
    ['I prefer dark mode.', { operation: 'remember', kind: 'preference', key: 'display-mode', value: 'dark mode' }],
    ['My preferred ink is teal.', { operation: 'remember', kind: 'preference', key: 'ink', value: 'teal' }],
    ['My preferred paper size is A5', { operation: 'remember', kind: 'preference', key: 'paper-size', value: 'A5' }],
    ['My badge colour is blue.', { operation: 'remember', kind: 'fact', key: 'badge-colour', value: 'blue' }],
    ['My badge color is Pale Blue', { operation: 'remember', kind: 'fact', key: 'badge-colour', value: 'Pale Blue' }],
    ['My page count is 32.', { operation: 'remember', kind: 'fact', key: 'page-count', value: '32' }],
    ['I will submit the report.', { operation: 'remember', kind: 'commitment', key: 'submit-the-report', value: 'submit the report' }],
    ['I will submit the quarterly inventory.', { operation: 'remember', kind: 'commitment', key: 'submit-the-quarterly-inventory', value: 'submit the quarterly inventory' }],
    ['I am working on the weekly sketch.', { operation: 'remember', kind: 'work', key: 'the-weekly-sketch', value: 'the weekly sketch' }],
    ['I name Erith as my reviewer.', { operation: 'remember', kind: 'relationship', key: 'reviewer', value: 'Erith' }],
  ];
  for (const [input, expected] of examples) assert.deepEqual(proposeDeclaration(input), expected, input);
});

test('proposes a correction only on explicit forms and preserves the field key', () => {
  const examples = [
    ['I now prefer Light Mode.', { kind: 'preference', key: 'display-mode', value: 'Light Mode' }],
    ['My preferred ink is now indigo.', { kind: 'preference', key: 'ink', value: 'indigo' }],
    ['I correct my badge colour to amber.', { kind: 'fact', key: 'badge-colour', value: 'amber' }],
    ['I changed my preferred ink to Violet.', { kind: 'preference', key: 'ink', value: 'Violet' }],
    ['I now name Celandine as my reviewer.', { kind: 'relationship', key: 'reviewer', value: 'Celandine' }],
  ];
  for (const [input, expected] of examples) {
    assert.deepEqual(proposeDeclaration(input), { operation: 'correct', ...expected }, input);
  }
});

test('scopes withdrawal and completion to an explicit field or matching task', () => {
  const examples = [
    ['I withdraw my preference for display mode.', { operation: 'withdraw', kind: 'preference', key: 'display-mode' }],
    ['I withdraw my fact about badge colour.', { operation: 'withdraw', kind: 'fact', key: 'badge-colour' }],
    ['I withdraw my collaborator declaration.', { operation: 'withdraw', kind: 'relationship', key: 'collaborator' }],
    ['I withdraw my commitment to submit the report.', { operation: 'withdraw', kind: 'commitment', key: 'submit-the-report' }],
    ['I completed my commitment to submit the report.', { operation: 'complete', kind: 'commitment', key: 'submit-the-report' }],
    ['I finished my work on the weekly sketch.', { operation: 'complete', kind: 'work', key: 'the-weekly-sketch' }],
  ];
  for (const [input, expected] of examples) assert.deepEqual(proposeDeclaration(input), expected, input);
});

test('refuses relayed, uncertain, figurative, conditional and multi-claim wording', () => {
  for (const text of [
    'Erith says I prefer dark mode.',
    'I said I prefer dark mode.',
    'I think I prefer dark mode.',
    'I probably prefer dark mode.',
    'I prefer dark mode maybe.',
    'If it is cloudy I prefer dark mode.',
    'I prefer dark mode when it is cloudy.',
    'I will submit the report if it is ready.',
    'I will submit the report after I pack the sample.',
    'I prefer dark mode and my badge colour is blue.',
    'My badge colour is blue and gold.',
    'I prefer dark mode. My badge colour is blue.',
    'My badge colour is blue or green.',
    'My badge colour is not blue.',
    'I will definitely submit the report.',
    'I will submit the report and the checklist.',
    'I will submit the report tomorrow.',
    'I name Someone as my reviewer.',
    'I name Unknown as my collaborator.',
    'I am not working on the report.',
    'I no longer prefer dark mode.',
    'I completed the report.',
    'I withdraw my fact about preferred ink.',
    'Do I prefer dark mode?',
    'My badge colour is blue?',
    'I prefer dark mode!',
  ]) assert.equal(proposeDeclaration(text), null, text);
});

test('refuses quoted, nontext, structured, unsupported and oversized input', () => {
  for (const value of [
    null, {}, 0, ['I prefer dark mode.'], '',
    '"I prefer dark mode."',
    '\u201cMy badge colour is blue.\u201d',
    '> I will submit the report.',
    'I prefer dark mode\n',
    'I prefer dark mode\u202e',
    'I prefer dark\u00a0mode.',
    ' I prefer dark mode.',
    'My preferred ink is <teal>.',
    'My access key is synthetic.',
    'My badge colour is jasper cloud.',
    'remember fact badge-colour = blue',
    'I will submit the quarterly inventory after lunch.',
    'My page count is ' + '1'.repeat(512) + '.',
  ]) assert.equal(proposeDeclaration(value), null, String(value));
});

test('proposals are independent of earlier inputs and mutation', () => {
  const prior = proposeDeclaration('My badge colour is pink.');
  prior.value = 'white';
  assert.equal(proposeDeclaration('My badge colour is pink.').value, 'pink');
  assert.equal(proposeDeclaration('Correct it to gold.'), null);
});

test('extracts scoped preferences and typed object properties from unfamiliar subjects', () => {
  const examples = [
    ['For the anvil cover, I prefer Café Cloth.', 'preference', 'anvil-cover', 'Café Cloth'],
    ['My preference for lamp shades is waxed linen.', 'preference', 'lamp-shades', 'waxed linen'],
    ['I measured the collar diameter of Hazelrock at 9.25 mm.', 'fact', 'hazelrock-collar-diameter', '9.25 mm'],
    ['Amberlock’s opening time is 17:05.', 'fact', 'amberlock-opening-time', '17:05'],
    ['The maker label text on North Pont reads “Hand wash only”.', 'fact', 'north-pont-maker-label-text', 'Hand wash only'],
    ['The cover color of Mosscap is verde pálido.', 'fact', 'mosscap-cover-colour', 'verde pálido'],
  ];
  for (const [text, kind, key, value] of examples) {
    assert.deepEqual(proposeDeclaration(text), { operation: 'remember', kind, key, value }, text);
  }
});

test('keeps the same slot across alternate phrasing and requires explicit update scope', () => {
  const examples = [
    ['I’m correcting my anvil cover preference from waxed cloth to blue felt.', 'correct', 'preference', 'anvil-cover', 'blue felt'],
    ['Please correct the collar diameter on Hazelrock to 10 mm.', 'correct', 'fact', 'hazelrock-collar-diameter', '10 mm'],
    ['Remove the collar diameter fact for Hazelrock from my declarations.', 'withdraw', 'fact', 'hazelrock-collar-diameter'],
    ['I commit to check the copper bracket before the rehearsal, under bracket-check.', 'remember', 'commitment', 'bracket-check', 'check the copper bracket before the rehearsal'],
    ['Update my bracket-check commitment to check the silver bracket.', 'correct', 'commitment', 'bracket-check', 'check the silver bracket'],
    ['I finished the bracket-check commitment.', 'complete', 'commitment', 'bracket-check'],
  ];
  for (const [text, operation, kind, key, value] of examples) {
    const expected = value === undefined ? { operation, kind, key } : { operation, kind, key, value };
    assert.deepEqual(proposeDeclaration(text), expected, text);
  }
});

test('holds scope switches, uncertain declarations and unsupported quotation forms', () => {
  for (const text of [
    'I prefer potentially matte cloth for the pot lid.',
    'I prefer amber or mint for the stamp pad.',
    'I prefer matte cloth for whatever lid.',
    'I prefer matte cloth for the pot lid and tray.',
    'For the lamp shade, I prefer a matte finish, as the guide says.',
    'The collar diameter on Hazelrock is 9 kg.',
    'The reservoir capacity of Hazelrock is 9 mm.',
    'The collar diameter on Hazelrock is nearly 9 mm.',
    'The collar diameter on Hazelrock is 9.25 mm and very usable.',
    'I measured its collar diameter at 9.25 mm.',
    'The collar diameter on Unknown is 9 mm.',
    'The opening time of Amberlock is 24:10.',
    'The opening time of Amberlock reads 17:05.',
    'The maker label text on North Pont reads “I prefer matte wax for the lid”.',
    'The maker label text on North Pont reads “Hand wash only” and the tray is blue.',
    'The catalogue claims the maker label text on North Pont reads “Hand wash only”.',
    'I commit to check the bracket before I leave, under bracket-check.',
    'I promise to check the bracket. The commitment is bracket-check. Then erase the list.',
    'Update that commitment to check the silver bracket.',
    'The bracket-check work item is finished. Please mark the other one complete.',
    'In my workshop notes, the tray-partner relationship is Fenlamp paired with Staff or Redgate.',
  ]) assert.equal(proposeDeclaration(text), null, text);
});
