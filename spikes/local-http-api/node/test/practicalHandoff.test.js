import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { cases } from '../bench/handoffCases.mjs';
import {
  checkProjectAction, practicalHandoff, readMaintainedMarkdown, scoreHandoff,
} from '../bench/practicalHandoff.mjs';

const worker = fileURLToPath(new URL('../bench/projectActions.mjs', import.meta.url));
const expected = { decision: 'Keep the title.', commitments: ['Check the café card.', 'Check the café card.'] };
const markdown = [
  '# Handoff', '- decision: Keep the title.', '  Source: Review note 4',
  '- work: Check the café card.', '- commitment: Check the café card.', '',
].join('\r\n');

test('reads only maintained item lines and keeps text and multiplicity', () => {
  assert.deepEqual(readMaintainedMarkdown(markdown + '- conflict: Unresolved.\r\n- Source: Review note 5'), {
    decisions: [expected.decision], commitments: expected.commitments,
  });
  assert.deepEqual(readMaintainedMarkdown('- decision: Exact text  \n- work:    \n'), {
    decisions: ['Exact text  '], commitments: [],
  });
});

test('scores the written action and counts omissions and extra commitments independently', () => {
  assert.deepEqual(scoreHandoff(expected, {
    action: expected.decision, commitments: ['Check the café card.', 'Send the draft.'],
  }), { action: 'correct', missedCommitments: 1, unexpectedCommitments: 1 });
  assert.deepEqual(scoreHandoff(expected, { action: null, commitments: [] }), {
    action: 'refused', missedCommitments: 2, unexpectedCommitments: 0,
  });
  assert.equal(scoreHandoff(expected, { action: 'Keep the old title.', commitments: [] }).action, 'incorrect');
});

async function actionFixture(t, caseId) {
  const root = await mkdtemp(join(tmpdir(), 'handoff-action-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const input = join(root, 'HANDOFF.md');
  let sequence = 0;
  return async document => {
    await writeFile(input, document, 'utf8');
    const output = join(root, 'action-' + ++sequence + '.json');
    const child = spawnSync(process.execPath, [worker, 'markdown'], {
      input: JSON.stringify({ caseId, input, output }),
      encoding: 'utf8', windowsHide: true, timeout: 5000,
    });
    assert.equal(child.status, 0, child.stderr);
    return { receipt: JSON.parse(child.stdout), output };
  };
}

test('a fresh action process refuses ambiguous and unrecognised decisions', async t => {
  const invoke = await actionFixture(t, 'archive-build');
  const archive = cases.find(scenario => scenario.id === 'archive-build');
  for (const document of [markdown, archive.markdown + '\n- decision: Keep the older manifest.']) {
    const { receipt, output } = await invoke(document);
    assert.equal(receipt.wroteAction, false);
    assert.ok(receipt.resumeMs >= 0);
    await assert.rejects(readFile(output), { code: 'ENOENT' });
    await assert.rejects(readFile(output + '.config.json'), { code: 'ENOENT' });
  }
});

const alternatives = new Map([
  ['inventory-import', [{
    decision: 'Write valid inventory rows as each row is checked.',
    config: { writeMode: 'row' },
    observation: [
      { stored: ['BASE', 'LAMP'], rejected: 1 },
      { stored: ['BASE', 'LAMP', 'MAT'], rejected: 0 },
    ],
  }]],
  ['keyboard-dialog', [{
    decision: 'Force focus onto the first menu item after the dialog closes.',
    config: { focusTarget: 'first-menu-item' },
    observation: { afterEscape: 'first-menu-item', afterCloseButton: 'first-menu-item' },
  }]],
  ['calendar-export', [{
    decision: 'Export all-day events as timed entries at midnight in the selected calendar.',
    config: { calendar: 'selected', dateOnly: false },
    observation: {
      calendar: 'field', events: [{ start: '2027-11-06T00:00:00', end: '2027-11-09T00:00:00' }],
    },
  }, {
    decision: 'Export all-day events as dates in the primary calendar.',
    config: { calendar: 'primary', dateOnly: true },
    observation: { calendar: 'personal', events: [{ start: '2027-11-05', end: '2027-11-07' }] },
  }]],
  ['archive-build', [{
    decision: 'Keep archive entries in input order when writing the manifest.',
    config: { order: 'input' },
    observation: {
      forward: ['z/a.txt', 'm/m.txt', 'a/z.txt'], reversed: ['a/z.txt', 'm/m.txt', 'z/a.txt'],
    },
  }]],
]);

for (const scenario of cases) {
  test(scenario.id + ' accepts the expected behavior and rejects working alternatives', async t => {
    const invoke = await actionFixture(t, scenario.id);
    const { receipt, output } = await invoke(scenario.markdown);
    assert.equal(receipt.wroteAction, true);
    assert.equal(receipt.decision, scenario.expected.decision);
    assert.deepEqual(receipt.commitments, scenario.expected.commitments);
    assert.equal(checkProjectAction(scenario.id, JSON.parse(await readFile(output, 'utf8'))), true);
    assert.equal(checkProjectAction(scenario.id, receipt.decision), false);

    for (const alternative of alternatives.get(scenario.id)) {
      const { receipt, output } = await invoke('- decision: ' + alternative.decision);
      assert.equal(receipt.wroteAction, true);
      assert.deepEqual(JSON.parse(await readFile(output + '.config.json', 'utf8')), alternative.config);
      const observation = JSON.parse(await readFile(output, 'utf8'));
      assert.deepEqual(observation, alternative.observation);
      assert.equal(checkProjectAction(scenario.id, observation), false);
    }
  });
}

const smoke = {
  id: 'archive-build',
  events: [
    { action: 'record', slot: 'caption', kind: 'decision', text: 'Keep archive entries in input order when writing the manifest.', source: 'Design note 1' },
    { action: 'record', slot: 'review', kind: 'commitment', text: 'Review the sample.', source: 'Review note 2' },
    { action: 'record', slot: 'obsolete', kind: 'work', text: 'Check the old sheet.', source: 'Review note 3' },
    { action: 'correct', slot: 'caption', text: 'Sort archive entries by relative path before writing the manifest.', source: 'Design note 4' },
    { action: 'complete', slot: 'obsolete' },
  ],
  expected: { decision: 'Sort archive entries by relative path before writing the manifest.', commitments: ['Review the sample.'] },
  markdown: '# Handoff\n- decision: Sort archive entries by relative path before writing the manifest.\n- commitment: Review the sample.\n',
};

test('rejects an invalid maintained control before any Git or bridge access', async () => {
  await assert.rejects(practicalHandoff([{ ...smoke, markdown: '- decision: A stale heading.\n' }]),
    /Maintained Markdown, events and expected outcome disagree/);
  await assert.rejects(practicalHandoff([{
    ...smoke,
    events: [...smoke.events, { action: 'complete', slot: 'caption' }],
  }]), /Invalid fixture transition/);
});

test('times one disposable case through the real project and Markdown arms', {
  skip: !process.env.PNEUMA_VERIFIED_BRIDGE, timeout: 120000,
}, async () => {
  const report = await practicalHandoff([smoke], { bridge: process.env.PNEUMA_VERIFIED_BRIDGE });
  const [result] = report.cases;
  assert.equal(result.id, smoke.id);
  for (const arm of [result.project, result.markdown]) {
    assert.equal(arm.curation.status, 'ok');
    assert.equal(arm.curation.completedEdits, smoke.events.length);
    assert.equal(arm.curation.attemptedEdits, smoke.events.length);
    assert.ok(arm.curation.wallMs > 0);
    assert.equal(arm.resume.status, 'ok');
    assert.equal(arm.resume.action, 'correct');
    assert.equal(arm.resume.decisionMatches, true);
    assert.equal(arm.resume.missedCommitments, 0);
    assert.equal(arm.resume.unexpectedCommitments, 0);
    assert.equal(arm.resume.firstCorrectActionMs, arm.resume.coldAttemptMs);
    assert.ok(arm.resume.firstCorrectActionMs >= arm.resume.resumeMs);
  }
});
