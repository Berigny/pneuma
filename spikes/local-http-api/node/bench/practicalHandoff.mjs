import { spawnSync } from 'node:child_process';
import { mkdtemp, mkdir, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';
import { readMaintainedMarkdown } from './projectActions.mjs';

export { readMaintainedMarkdown };

const script = fileURLToPath(import.meta.url);
const worker = fileURLToPath(new URL('./projectActions.mjs', import.meta.url));
const arms = ['project', 'markdown'];
const kinds = new Set(['decision', 'work', 'commitment', 'conflict']);
const openKinds = new Set(['work', 'commitment']);
const hostEnv = Object.fromEntries(Object.entries(process.env).filter(([name]) =>
  ['PATH', 'SYSTEMROOT', 'WINDIR', 'TMP', 'TEMP', 'TMPDIR'].includes(name.toUpperCase())));
const singleLine = value => typeof value === 'string' && Boolean(value.trim()) && !/[\r\n]/u.test(value);

// Expected app observations are checked in the parent after the worker exits.
const actionChecks = new Map([
  ['inventory-import', [
    { stored: ['BASE'], rejected: 1 },
    { stored: ['BASE', 'LAMP', 'MAT'], rejected: 0 },
  ]],
  ['keyboard-dialog', { afterEscape: 'toolbar-settings', afterCloseButton: 'footer-settings' }],
  ['calendar-export', { calendar: 'field', events: [{ start: '2027-11-06', end: '2027-11-09' }] }],
  ['archive-build', {
    forward: ['a/z.txt', 'm/m.txt', 'z/a.txt'], reversed: ['a/z.txt', 'm/m.txt', 'z/a.txt'],
  }],
]);

export function checkProjectAction(caseId, observation) {
  return actionChecks.has(caseId) && isDeepStrictEqual(observation, actionChecks.get(caseId));
}

function textDifference(wanted, supplied) {
  const remaining = new Map();
  for (const text of supplied) remaining.set(text, (remaining.get(text) ?? 0) + 1);
  let missing = 0;
  for (const text of wanted) {
    const count = remaining.get(text) ?? 0;
    if (count) remaining.set(text, count - 1);
    else missing++;
  }
  return missing;
}

// Check the resumed decision text and count repeated obligations independently.
export function scoreHandoff(expected, { action, commitments }) {
  return {
    action: action === null ? 'refused' : action === expected.decision ? 'correct' : 'incorrect',
    missedCommitments: textDifference(expected.commitments, commitments),
    unexpectedCommitments: textDifference(commitments, expected.commitments),
  };
}

function editMarkdown(active, event) {
  const old = active.get(event.slot);
  if (event.action === 'record' && !old && kinds.has(event.kind)
      && singleLine(event.text) && singleLine(event.source)) {
    active.set(event.slot, { kind: event.kind, text: event.text, source: event.source });
  } else if (event.action === 'correct' && old && singleLine(event.text) && singleLine(event.source)) {
    active.set(event.slot, { ...old, text: event.text, source: event.source });
  } else if (old && (event.action === 'withdraw'
      || (event.action === 'complete' && openKinds.has(old.kind)))) {
    active.delete(event.slot);
  } else {
    throw new TypeError('Invalid fixture transition');
  }
}

function renderMarkdown(active) {
  const lines = ['# Maintained handoff'];
  for (const { kind, text, source } of active.values()) {
    lines.push('- ' + kind + ': ' + text, '  Source: ' + source);
  }
  return lines.join('\n') + '\n';
}

function checkCurrent(review, expected) {
  const { decisions, commitments } = review;
  const outcome = scoreHandoff(expected, {
    action: decisions.length === 1 ? decisions[0] : null, commitments,
  });
  return outcome.action === 'correct' && !outcome.missedCommitments && !outcome.unexpectedCommitments;
}

function validateCases(cases) {
  if (!Array.isArray(cases) || !cases.length) throw new TypeError('Expected synthetic handoff cases');
  const ids = new Set();
  for (const scenario of cases) {
    const { id, events, expected, markdown } = scenario;
    if (!actionChecks.has(id) || ids.has(id) || !Array.isArray(events) || !events.length
        || !singleLine(expected?.decision) || !Array.isArray(expected?.commitments)
        || !expected.commitments.every(singleLine) || typeof markdown !== 'string') {
      throw new TypeError('Invalid handoff fixture');
    }
    ids.add(id);
    const active = new Map();
    const slots = new Set();
    for (const event of events) {
      if (!singleLine(event?.slot) || (event.action === 'record' && slots.has(event.slot))) {
        throw new TypeError('Invalid fixture slot');
      }
      editMarkdown(active, event);
      slots.add(event.slot);
    }
    if (!checkCurrent(readMaintainedMarkdown(markdown), expected)
        || !checkCurrent(readMaintainedMarkdown(renderMarkdown(active)), expected)) {
      throw new Error('Maintained Markdown, events and expected outcome disagree for ' + id);
    }
  }
}

function git(directory, args, input) {
  const env = {
    ...hostEnv,
    GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_ALLOW_PROTOCOL: '', GIT_TERMINAL_PROMPT: '0',
    GIT_AUTHOR_NAME: 'Fixture author', GIT_COMMITTER_NAME: 'Fixture author',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_DATE: '2026-12-01T00:00:00Z', GIT_COMMITTER_DATE: '2026-12-01T00:00:00Z',
  };
  const process = spawnSync('git', args, {
    cwd: directory, env, input, windowsHide: true, timeout: 5000, encoding: 'utf8',
  });
  if (process.error || process.status !== 0) throw new Error('Synthetic Git setup failed');
  return process.stdout.trim();
}

export async function fixture(root, bridge) {
  const directory = join(root, 'repo');
  await mkdir(directory);
  git(directory, ['init', '-q', '--initial-branch=main']);
  const tree = git(directory, ['mktree'], '');
  const revision = git(directory, ['commit-tree', tree, '-m', 'Synthetic foundation']);
  git(directory, ['update-ref', 'refs/heads/main', revision]);
  return {
    project: { directory, bridge, stateDir: join(root, 'vault-state'), credentialPath: join(root, 'fixture-access') },
    markdown: join(directory, 'HANDOFF.md'),
  };
}

export async function curate(scenario, arm, paths) {
  const ids = new Map();
  let edit;
  let setupMs = 0;
  if (arm === 'project') {
    const { enrollProject, openProject } = await import('../src/projectHost.js');
    const started = performance.now();
    await enrollProject(paths.project);
    setupMs = performance.now() - started;
    edit = async ({ action, slot, ...fields }) => {
      const project = await openProject(paths.project);
      if (action === 'record') {
        const { id } = await project.change({ action, ...fields });
        ids.set(slot, id);
      } else {
        await project.change({ action, id: ids.get(slot), ...fields });
      }
    };
  } else {
    const active = new Map();
    edit = async (event, last) => {
      editMarkdown(active, event);
      // The final edit installs the independently maintained document. Its
      // current fields were checked against both the event replay and the key.
      await writeFile(paths.markdown, last ? scenario.markdown : renderMarkdown(active), { encoding: 'utf8', flush: true });
    };
  }
  let wallMs = 0;
  let completedEdits = 0;
  for (const [index, event] of scenario.events.entries()) {
    const started = performance.now();
    try {
      await edit(event, index === scenario.events.length - 1);
      completedEdits++;
    } catch {
      return { status: 'curation-failed', setupMs, wallMs: wallMs + performance.now() - started,
        completedEdits, attemptedEdits: index + 1 };
    }
    wallMs += performance.now() - started;
  }
  return { status: 'ok', setupMs, wallMs, completedEdits, attemptedEdits: completedEdits };
}

export async function coldAttempt(arm, paths, output, { id: caseId, expected }) {
  const started = performance.now();
  const child = spawnSync(process.execPath, [worker, arm], {
    input: JSON.stringify({ input: paths[arm], output, caseId }), env: hostEnv, encoding: 'utf8',
    windowsHide: true, timeout: 120000, maxBuffer: 1024 * 1024,
  });
  const coldAttemptMs = performance.now() - started;
  if (child.error || child.status !== 0) {
    return { status: 'resume-failed', coldAttemptMs, firstCorrectActionMs: null };
  }
  const result = JSON.parse(child.stdout);
  const score = scoreHandoff(expected, { action: result.decision, commitments: result.commitments });
  let action = 'refused';
  if (result.wroteAction) {
    const observation = JSON.parse(await readFile(output, 'utf8'));
    action = checkProjectAction(caseId, observation) ? 'correct' : 'incorrect';
  }
  return {
    status: 'ok', coldAttemptMs, resumeMs: result.resumeMs,
    ...score,
    decisionMatches: score.action === 'correct',
    action, firstCorrectActionMs: action === 'correct' ? coldAttemptMs : null,
  };
}

/** Run the supplied independent cases in disposable directories. */
export async function practicalHandoff(cases, { bridge } = {}) {
  validateCases(cases);
  if (typeof bridge !== 'string' || !bridge) throw new TypeError('Set PNEUMA_VERIFIED_BRIDGE');
  bridge = await realpath(resolve(bridge));
  const root = await mkdtemp(join(await realpath(tmpdir()), 'practical-handoff-'));
  const results = [];
  try {
    for (const [index, scenario] of cases.entries()) {
      const directory = join(root, String(index + 1));
      await mkdir(directory);
      const paths = await fixture(directory, bridge);
      const order = index % 2 === 0 ? arms : [...arms].reverse();
      const result = { id: scenario.id, order, events: scenario.events.length };
      for (const arm of order) {
        let curation;
        try {
          curation = await curate(scenario, arm, paths);
        } catch {
          curation = { status: 'setup-failed', completedEdits: 0, attemptedEdits: 0, wallMs: 0 };
        }
        const resume = curation.status === 'ok'
          ? await coldAttempt(arm, paths, join(directory, arm + '-first-action.json'), scenario)
          : null;
        result[arm] = { curation, resume };
      }
      results.push(result);
    }
  } finally {
    await rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
  return {
    version: 'practical-handoff/2',
    timing: {
      unit: 'ms',
      curation: 'Active machine wall time across edits, including a flushed Markdown save per event. Project enrollment reported separately. Shared Git setup excluded.',
      coldAttempt: 'Deterministic scripted machine time from fresh Node process through toy app configuration and observed output. Independent verification is outside this timing. Normal OS caches retained.',
      resume: 'Child time to obtain current rows, including project module load when applicable.',
      human: 'Human task success and effort are unmeasured.',
    },
    cases: results,
  };
}

async function cli(args) {
  if (args.length === 1 && args[0] === '--help') {
    return 'Set PNEUMA_VERIFIED_BRIDGE and run node bench/practicalHandoff.mjs for JSON.';
  }
  if (args.length) throw new Error('Invalid benchmark arguments');
  const { cases } = await import('./handoffCases.mjs');
  const report = await practicalHandoff(cases, { bridge: process.env.PNEUMA_VERIFIED_BRIDGE });
  if (report.cases.some(row => arms.some(arm => row[arm].resume?.action !== 'correct'
      || row[arm].resume.missedCommitments || row[arm].resume.unexpectedCommitments))) {
    process.exitCode = 1;
  }
  return JSON.stringify(report, null, 2);
}

if (process.argv[1] && resolve(process.argv[1]) === script) {
  try {
    process.stdout.write(await cli(process.argv.slice(2)) + '\n');
  } catch (error) {
    process.stderr.write('Synthetic handoff benchmark failed. ' + error.message + '\n');
    process.exitCode = 1;
  }
}
