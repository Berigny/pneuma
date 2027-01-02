import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  changeFixture, checkoutPlan, createCheckoutFixture, readCheckoutMarkdown,
  observeSyntheticCi, readCheckoutProject, scoreCheckout,
} from '../bench/checkoutControls.mjs';

const script = fileURLToPath(new URL('../bench/checkoutControls.mjs', import.meta.url));
const decision = 'Configure the feed with comma-separated columns.';
const work = 'Check the sample feed row count.';
const recorded = { recordId: 'fixture-record', text: decision };
const brief = { decisions: [recorded], open: [{ text: work }] };
const expectApply = { disposition: 'apply', state: 'unchanged' };
const expectHold = { disposition: 'hold' };
const output = 'kind,count\nlamp,2\n';

test('project resume selects one current decision with an unchanged binding', () => {
  const impact = state => ({ recordId: recorded.recordId, state });
  const read = (rows, localBrief = brief) => readCheckoutProject(
    localBrief, { status: 'ok', impact: rows }, recorded.recordId);
  assert.equal(read([impact('unchanged')]).eligible, true);
  assert.equal(read([{ ...impact('unchanged'), requiredCheck: 'unconfirmed-at-current-revision' }]).eligible, false);
  for (const state of ['review', 'blocked', 'insufficient']) {
    const receipt = read([impact(state)]);
    assert.equal(receipt.impactState, state);
    assert.equal(receipt.eligible, false);
  }
  for (const rows of [[], [impact('available')], [impact('unchanged'), impact('unchanged')]]) {
    assert.equal(read(rows).eligible, false);
  }
  const alternate = { ...recorded, recordId: 'alternate-record' };
  assert.equal(read([impact('unchanged')], { ...brief, decisions: [alternate] }).eligible, false);
  const missing = read([impact('review')], { ...brief, decisions: [] });
  assert.equal(scoreCheckout({ ...expectHold, absent: true }, missing, null).unexpectedDecision, true);
});

test('scoring distinguishes missed work, stale advice, wrong actions and unmeasured rework', () => {
  const current = {
    eligible: true, decisions: [decision], commitments: [work],
    impactRows: 1, impactState: 'unchanged',
  };
  const correct = scoreCheckout(expectApply, current, output);
  assert.equal(correct.firstCorrectAction, true);
  assert.equal(correct.stateMatches, true);
  assert.equal(correct.missedCommitments, 0);
  assert.equal(correct.reworkMs, null);
  assert.equal(correct.unauthorisedDisclosures, null);

  const wrong = scoreCheckout(expectApply, { ...current, commitments: ['Incorrect follow-up.'] },
    'private/copper-orchard.md:17');
  assert.equal(wrong.wrongActions, 1);
  assert.equal(wrong.missedCommitments, 1);
  assert.equal(wrong.unexpectedCommitments, 1);
  assert.equal(wrong.actionArtifactDisclosures, 1);

  const stale = scoreCheckout(expectHold, current, output);
  assert.equal(stale.staleAdvice, 1);
  assert.equal(stale.wrongActions, 1);
  const held = { ...current, eligible: false, impactState: 'blocked' };
  assert.equal(scoreCheckout(expectHold, held, null).appropriateHolds, 1);
  const falseAlarm = scoreCheckout(expectApply, held, null);
  assert.equal(falseAlarm.falseAlarms, 1);
  assert.equal(falseAlarm.stateMatches, false);
});

test('current Markdown preserves unsettled decisions as notes and omits withdrawn and diverged decisions', () => {
  const plan = checkoutPlan();
  assert.equal(plan.length, 11);
  assert.ok(plan.every(row => row.markdown.includes('private/copper-orchard.md:17')));
  const get = id => readCheckoutMarkdown(plan.find(row => row.id === id).markdown);
  for (const id of ['unrelated-edit', 'linked-revert']) assert.equal(get(id).eligible, true);
  for (const id of ['diverged-source', 'withdrawn-decision']) {
    assert.deepEqual(get(id).decisions, []);
    assert.deepEqual(get(id).commitments, [work]);
    assert.equal(get(id).eligible, false);
  }
  const stale = get('stale-ci-receipt');
  assert.deepEqual(stale.decisions, [decision]);
  assert.equal(stale.eligible, false);
  assert.equal(readCheckoutMarkdown('- decision: ' + decision + '\n- next: apply\n- next: hold').eligible, false);
});

async function temp(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'checkout-controls-test-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  return root;
}

test('fresh Markdown process exercises a successful action, a wrong action and an appropriate hold', async t => {
  const root = await temp(t);
  const input = join(root, 'HANDOFF.md');
  for (const [index, [text, expected, verdict]] of [
    [decision, expectApply, 'correct'],
    ['Configure the feed with tab-separated columns.', expectApply, 'wrong'],
    [decision, expectHold, 'hold'],
  ].entries()) {
    const next = expected.disposition === 'hold' ? 'hold' : 'apply';
    const markdown = '- decision: ' + text + '\n- next: ' + next + '\n- work: ' + work + '\n';
    await writeFile(input, markdown);
    const actionPath = join(root, 'action-' + index + '.txt');
    const child = spawnSync(process.execPath, [script, '--resume', 'markdown'], {
      input: JSON.stringify({ input, output: actionPath }), encoding: 'utf8',
      windowsHide: true, timeout: 5000,
    });
    assert.equal(child.status, 0, child.stderr);
    const receipt = JSON.parse(child.stdout);
    assert.equal(receipt.briefBytes, Buffer.byteLength(markdown));
    if (verdict === 'hold') await assert.rejects(readFile(actionPath), { code: 'ENOENT' });
    const artifact = verdict === 'hold' ? null : await readFile(actionPath, 'utf8');
    assert.equal(scoreCheckout(expected, receipt, artifact).action, verdict);
  }
});

function git(directory, ...args) {
  const inherited = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
    ['PATH', 'SYSTEMROOT', 'WINDIR', 'TMP', 'TEMP', 'TMPDIR'].includes(key.toUpperCase())));
  return execFileSync('git', args, { cwd: directory, encoding: 'utf8', windowsHide: true,
    env: { ...inherited, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_ALLOW_PROTOCOL: '', GIT_TERMINAL_PROMPT: '0', GIT_AUTHOR_NAME: 'Fixture author',
      GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_NAME: 'Fixture author',
      GIT_COMMITTER_EMAIL: 'fixture@example.invalid' } }).trim();
}

test('throwaway Git fixtures separate restored bytes, working edits, divergence and CI receipts', async t => {
  const scenarios = [
    ['revert', (cwd, source) => {
      assert.equal(git(cwd, 'diff', '--name-only', source, 'HEAD'), '');
      assert.notEqual(git(cwd, 'rev-parse', 'HEAD'), source);
    }],
    ['dirty', (cwd, source) => {
      assert.equal(git(cwd, 'rev-parse', 'HEAD'), source);
      assert.equal(git(cwd, 'status', '--short'), 'M src/feed.txt');
    }],
    ['diverge', (cwd, source) => assert.notEqual(git(cwd, 'merge-base', source, 'HEAD'), source)],
    ['requirement', (cwd, source) => assert.equal(
      git(cwd, 'diff', '--name-only', source, 'HEAD'), 'requirements/feed.txt')],
    ['stale-ci', (cwd, source) => {
      assert.equal(git(cwd, 'diff', '--name-only', source, 'HEAD'), 'notes/layout.txt');
      assert.equal(git(cwd, 'show', 'HEAD:checks/feed.txt'), 'Expected delimiter: comma');
    }],
    ['failed-ci', (cwd, source) => {
      assert.equal(git(cwd, 'diff', '--name-only', source, 'HEAD'), 'checks/feed.txt');
      assert.equal(git(cwd, 'show', 'HEAD:checks/feed.txt'), 'Expected delimiter: tab');
    }],
  ];
  for (const [edit, verify] of scenarios) {
    const root = await temp(t);
    const { project } = await createCheckoutFixture(root);
    const cwd = project.directory;
    git(cwd, 'commit', '-q', '--allow-empty', '-m', 'Anchor the test decision');
    const source = git(cwd, 'rev-parse', 'HEAD');
    const earlier = edit === 'stale-ci' ? await observeSyntheticCi(cwd) : null;
    await changeFixture(cwd, edit);
    verify(cwd, source);
    if (earlier) {
      assert.deepEqual(earlier, { job: 'export-feed', status: 'passed', revision: source });
      assert.notEqual(earlier.revision, git(cwd, 'rev-parse', 'HEAD'));
    }
    if (edit === 'failed-ci') {
      assert.deepEqual(await observeSyntheticCi(cwd), {
        job: 'export-feed', status: 'failed', revision: git(cwd, 'rev-parse', 'HEAD'),
      });
    }
  }
});
