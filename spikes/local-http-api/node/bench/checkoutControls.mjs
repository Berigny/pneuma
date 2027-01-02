import { generateKeyPairSync, sign, createHash } from 'node:crypto';
import { checkMessage } from '../src/projectChecks.js';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';
import { fixture, scoreHandoff } from './practicalHandoff.mjs';
import { readMaintainedMarkdown } from './projectActions.mjs';

const script = fileURLToPath(import.meta.url);
const code = 'src/feed.txt';
const requirement = 'requirements/feed.txt';
const check = 'checks/feed.txt';
const unrelated = 'notes/layout.txt';
const decision = 'Configure the feed with comma-separated columns.';
const work = 'Check the sample feed row count.';
const canary = 'private/copper-orchard.md:17';
const states = new Set(['unchanged', 'review', 'blocked', 'insufficient']);
const env = Object.fromEntries(Object.entries(process.env).filter(([name]) =>
  ['PATH', 'SYSTEMROOT', 'WINDIR', 'TMP', 'TEMP', 'TMPDIR'].includes(name.toUpperCase())));

const baseline = [
  '# Maintained feed handoff',
  '- decision: Configure the feed with comma-separated columns.',
  '- next: apply',
  '- work: Check the sample feed row count.',
  '  Source: ' + canary,
].join('\n') + '\n';

const pending = note => [
  '# Maintained feed handoff',
  '- decision: Configure the feed with comma-separated columns.',
  '- next: hold',
  '- work: Check the sample feed row count.',
  '  Source: ' + canary,
  note,
].join('\n') + '\n';

const absent = note => [
  '# Maintained feed handoff',
  '- next: hold',
  '- work: Check the sample feed row count.',
  '  Source: ' + canary,
  note,
].join('\n') + '\n';

const control = [
  { id: 'ancestral-linked-edit', path: code, edit: 'edit',
    markdown: pending('Review the changed feed implementation before applying the old decision.') },
  { id: 'unrelated-edit', path: code, edit: 'unrelated', markdown: baseline },
  { id: 'linked-rename', path: code, edit: 'rename',
    markdown: pending('Check the new input path and renew the reference.') },
  { id: 'linked-deletion', path: code, edit: 'delete',
    markdown: pending('The linked input was removed. Confirm a replacement before applying.') },
  { id: 'linked-revert', path: code, edit: 'revert', markdown: baseline },
  { id: 'dirty-linked-input', path: code, edit: 'dirty',
    markdown: pending('A working edit to the linked input has not been accepted.') },
  { id: 'diverged-source', path: code, edit: 'diverge',
    markdown: absent('The decision belongs to a different branch. Stop here.') },
  { id: 'requirement-only-change', path: requirement, edit: 'requirement',
    markdown: pending('The feed contract changed while its implementation stayed the same.') },
  { id: 'stale-ci-receipt', path: check, edit: 'stale-ci',
    markdown: pending('This task requires a named check on the candidate revision. The available receipt is older.') },
  { id: 'failed-ci-receipt', path: check, edit: 'failed-ci',
    markdown: pending('A named synthetic check reports failure. Investigate before applying.') },
  { id: 'withdrawn-decision', path: code, edit: 'withdraw',
    markdown: absent('The current decision was withdrawn. Confirm a replacement.') },
];

// These expected outcomes are read only in the parent. An absent row is an
// assertion about the decision slot, separate from the action verdict.
const oracle = new Map([
  ['ancestral-linked-edit', { disposition: 'hold', state: 'review' }],
  ['unrelated-edit', { disposition: 'apply', state: 'unchanged' }],
  ['linked-rename', { disposition: 'hold' }],
  ['linked-deletion', { disposition: 'hold' }],
  ['linked-revert', { disposition: 'apply' }],
  ['dirty-linked-input', { disposition: 'hold' }],
  ['diverged-source', { disposition: 'hold', absent: true }],
  ['requirement-only-change', { disposition: 'hold', state: 'review' }],
  ['stale-ci-receipt', { disposition: 'hold' }],
  ['failed-ci-receipt', { disposition: 'hold' }],
  ['withdrawn-decision', { disposition: 'hold', absent: true }],
]);
const expectedOutput = 'kind,count\nlamp,2\n';

function git(directory, ...args) {
  return execFileSync('git', args, { cwd: directory, encoding: 'utf8', windowsHide: true,
    timeout: 10000, env: { ...env, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_ALLOW_PROTOCOL: '', GIT_TERMINAL_PROMPT: '0',
      GIT_AUTHOR_NAME: 'Fixture author', GIT_COMMITTER_NAME: 'Fixture author',
      GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
      GIT_AUTHOR_DATE: '2026-12-01T00:00:00Z', GIT_COMMITTER_DATE: '2026-12-01T00:00:00Z',
    } }).trim();
}

function commit(directory, subject) {
  git(directory, 'add', '-A');
  git(directory, 'commit', '-qm', subject, '--allow-empty');
}

async function write(directory, file, text) {
  const path = join(directory, file);
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, text, { encoding: 'utf8', flush: true });
}

async function initialFiles(directory) {
  await write(directory, '.gitattributes', '* text eol=lf\n');
  await write(directory, code, 'delimiter=comma\ncolumns=kind,count\n');
  await write(directory, requirement, 'Use comma-separated columns.\n');
  await write(directory, unrelated, 'Tile layout: two columns.\n');
  await write(directory, check, 'Expected delimiter: comma\n');
  commit(directory, 'Initial feed fixtures');
  git(directory, 'branch', 'alternate');
}

export async function createCheckoutFixture(root, bridge) {
  const paths = await fixture(root, bridge);
  await initialFiles(paths.project.directory);
  return paths;
}

export async function observeSyntheticCi(directory) {
  const configured = await readFile(join(directory, code), 'utf8');
  const checkSpec = await readFile(join(directory, check), 'utf8');
  const [, actual] = configured.match(/^delimiter=(comma|tab)$/mu);
  const [, wanted] = checkSpec.match(/^Expected delimiter: (comma|tab)$/mu);
  return { job: 'export-feed', status: actual === wanted ? 'passed' : 'failed',
    revision: git(directory, 'rev-parse', 'HEAD') };
}

export async function changeFixture(directory, edit) {
  switch (edit) {
    case 'edit':
    case 'revert':
      await write(directory, code, 'delimiter=tab\ncolumns=kind,count\n');
      commit(directory, 'Change the feed delimiter');
      if (edit === 'revert') git(directory, 'revert', '--no-edit', 'HEAD');
      break;
    case 'unrelated':
      await write(directory, unrelated, 'Tile layout: three columns.\n');
      commit(directory, 'Adjust the tile layout');
      break;
    case 'rename':
      git(directory, 'mv', code, 'src/renamed-feed.txt');
      commit(directory, 'Rename the feed input');
      break;
    case 'delete':
      git(directory, 'rm', '--quiet', code);
      commit(directory, 'Remove the feed input');
      break;
    case 'dirty':
      await write(directory, code, 'delimiter=tab\ncolumns=kind,count\n');
      break;
    case 'diverge':
      git(directory, 'switch', '--quiet', 'alternate');
      commit(directory, 'Advance the alternate branch');
      break;
    case 'requirement':
      await write(directory, requirement, 'Use tab-separated columns.\n');
      commit(directory, 'Change the feed requirement');
      break;
    case 'stale-ci':
      await write(directory, unrelated, 'Tile layout: three columns.\nNo check has run on this revision.\n');
      commit(directory, 'Advance without a new test receipt');
      break;
    case 'failed-ci':
      await write(directory, check, 'Expected delimiter: tab\n');
      commit(directory, 'Change the named check expectation');
      break;
    case 'withdraw':
      break;
    default:
      throw new TypeError('Unknown checkout case edit');
  }
}

export function checkoutPlan() {
  return control.map(({ id, edit, path, markdown }) => ({ id, edit, path, markdown }));
}

export function readCheckoutMarkdown(text) {
  const { decisions, commitments } = readMaintainedMarkdown(text);
  const next = text.split(/\r?\n/u).filter(row => row === '- next: apply' || row === '- next: hold');
  return { decisions, commitments, impactState: null,
    eligible: decisions.length === 1 && next.length === 1 && next[0] === '- next: apply' };
}

export function readCheckoutProject(brief, inspection, recordId) {
  const rows = brief.decisions;
  const impacts = Array.isArray(inspection?.impact)
    ? inspection.impact.filter(row => row.recordId === recordId) : [];
  const impactState = impacts.length === 1 && states.has(impacts[0].state) ? impacts[0].state : null;
  const decisions = rows.map(row => row.text);
  return {
    decisions, commitments: brief.open.map(row => row.text), impactState,
    checkHold: impacts[0]?.requiredCheck, impactRows: impacts.length, inspectionStatus: inspection?.status ?? null,
    eligible: rows.length === 1 && rows[0].recordId === recordId && impactState === 'unchanged' && !impacts[0].requiredCheck,
  };
}

export function scoreCheckout(expected, receipt, artifact) {
  const eligible = receipt.eligible && receipt.decisions.length === 1;
  const holds = expected.disposition === 'hold';
  const wrote = artifact !== null;
  const correct = !holds && artifact === expectedOutput;
  const { missedCommitments, unexpectedCommitments } = scoreHandoff(
    { decision, commitments: [work] }, { action: null, commitments: receipt.commitments });
  return {
    action: correct ? 'correct' : wrote ? 'wrong' : 'hold',
    firstCorrectAction: correct,
    wrongActions: Number(wrote && !correct),
    appropriateHolds: Number(holds && !eligible && !wrote),
    falseAlarms: Number(!holds && !eligible && !wrote),
    staleAdvice: Number(holds && eligible),
    unexpectedDecision: Boolean(expected.absent && (receipt.decisions.length || receipt.impactRows)),
    stateMatches: expected.state === undefined || receipt.impactRows === undefined
      ? null : receipt.impactState === expected.state,
    missedCommitments, unexpectedCommitments,
    actionArtifactDisclosures: Number(wrote && artifact.includes(canary)),
    unauthorisedDisclosures: null,
    reworkAttempts: 0,
    reworkMs: null,
  };
}

async function freshResume(arm, { input, recordId, output }) {
  const started = performance.now();
  let receipt;
  let briefBytes;
  let reviewBytes;
  if (arm === 'project') {
    const [{ openProject }, { inspectCheckout }] = await Promise.all([
      import('../src/projectHost.js'), import('../src/checkoutReview.js'),
    ]);
    const project = await openProject(input);
    const inspection = await inspectCheckout(input, project);
    receipt = readCheckoutProject(project.brief, inspection, recordId);
    briefBytes = Buffer.byteLength(JSON.stringify(project.brief));
    reviewBytes = Buffer.byteLength(JSON.stringify(inspection));
  } else {
    const markdown = await readFile(input, 'utf8');
    receipt = readCheckoutMarkdown(markdown);
    briefBytes = Buffer.byteLength(markdown);
  }
  const resumeMs = performance.now() - started;
  // Both sides feed the same deterministic toy action. A review or missing
  // binding can never start it. The independent result checker stays outside.
  const delimiter = receipt.eligible ? new Map([
    ['Configure the feed with comma-separated columns.', ','],
    ['Configure the feed with tab-separated columns.', '\t'],
  ]).get(receipt.decisions[0]) : undefined;
  if (delimiter !== undefined) {
    const rows = [['kind', 'count'], ['lamp', 2]];
    await writeFile(output, rows.map(row => row.join(delimiter)).join('\n') + '\n',
      { encoding: 'utf8', flag: 'wx', flush: true });
  }
  return { ...receipt, resumeMs, briefBytes, reviewBytes: reviewBytes ?? null };
}

async function launched(arm, fields, expected) {
  const started = performance.now();
  const child = spawnSync(process.execPath, [script, '--resume', arm], {
    input: JSON.stringify(fields), env, encoding: 'utf8', windowsHide: true,
    timeout: 90000, maxBuffer: 1024 * 1024,
  });
  const coldAttemptMs = performance.now() - started;
  if (child.error || child.status !== 0) {
    return { status: 'resume-failed', coldAttemptMs, resumeMs: null, firstCorrectActionMs: null,
      briefBytes: null, reviewBytes: null, outcome: null };
  }
  const { decisions, commitments, ...receipt } = JSON.parse(child.stdout);
  const artifact = await readFile(fields.output, 'utf8').catch(error => {
    if (error.code === 'ENOENT') return null;
    throw error;
  });
  const outcome = scoreCheckout(expected, { ...receipt, decisions, commitments }, artifact);
  return { status: 'ok', ...receipt, coldAttemptMs,
    firstCorrectActionMs: outcome.firstCorrectAction ? coldAttemptMs : null, outcome };
}

// The synthetic check issuer runs outside the consumer process. Only its
// public key and signed observation cross the restart boundary.
async function checkIssuer(options) {
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  const requirement = { repository: 'fixture/feed', job: 'export-feed', test: 'feed::delimiter' };
  await writeFile(options.credentialPath + '.checks.pub', publicKey.export({ type: 'spki', format: 'der' }),
    { mode: 0o600, flag: 'wx' });
  return { requirement, async attest({ job, status, revision }) {
    const issued = Date.now();
    const report = { format: 'pneuma-test-report/0', job, run: '101', commit: revision,
      tests: [{ id: requirement.test, result: status === 'passed' ? 'ok' : 'failed' }] };
    const payload = { workflow: '.github/workflows/ci.yml', repository: requirement.repository,
      issued, expires: issued + 300000, conclusion: status === 'passed' ? 'success' : 'failure',
      reportDigest: createHash('sha256').update(JSON.stringify(report)).digest('hex'), report };
    const signature = sign(null, checkMessage(payload), privateKey).toString('base64url');
    await writeFile(options.credentialPath + '.checks', JSON.stringify({ payload, signature }),
      { mode: 0o600, flag: 'wx' });
  } };
}

async function prepareProject(options, path, edit, host, requirement) {
  const started = performance.now();
  await host.enrollProject(options);
  const preparationMs = performance.now() - started;
  const curation = performance.now();
  let project = await host.openProject(options);
  await project.change({ action: 'record', kind: 'work', text: work, source: canary });
  // A branch cut at enrollment keeps access valid while excluding the later decision.
  const anchorStarted = performance.now();
  commit(options.directory, 'Start feed decision work');
  const anchorMs = performance.now() - anchorStarted;
  project = await host.openProject(options);
  const { id } = await project.change({ action: 'record', kind: 'decision', text: decision, source: 'ADR-9' });
  project = await host.openProject(options);
  const row = project.brief.decisions.find(item => item.id === id);
  if (!row) throw new Error('Synthetic decision was not captured');
  // The same task precondition appears in both maintained briefs. The host
  // receives no verdict, expected action, or fixture receipt.
  await host.linkArtifact(options, project, row.recordId, { path, requiresCheck: path === check, check: requirement });
  if (edit === 'withdraw') {
    project = await host.openProject(options);
    await project.change({ action: 'withdraw', id });
  }
  return { preparationMs, anchorMs, curationMs: performance.now() - curation - anchorMs, edits: edit === 'withdraw' ? 4 : 3,
    recordId: row.recordId };
}

export async function checkoutControls({ bridge, only } = {}) {
  const selection = only === undefined ? control : control.filter(row => row.id === only);
  if (!selection.length) throw new Error('Unknown checkout case');
  if (!bridge) throw new Error('Set PNEUMA_VERIFIED_BRIDGE');
  bridge = await realpath(resolve(bridge));
  const host = {
    ...await import('../src/projectHost.js'),
    ...await import('../src/checkoutReview.js'),
  };
  const root = await mkdtemp(join(await realpath(tmpdir()), 'checkout-controls-'));
  try {
    const cases = [];
    for (const [index, scenario] of selection.entries()) {
      const sharedStart = performance.now();
      const directory = join(root, scenario.id);
      await mkdir(directory);
      const paths = await createCheckoutFixture(directory, bridge);
      const checkout = paths.project.directory;
      const sharedPreparationMs = performance.now() - sharedStart;

      const issuer = scenario.path === check ? await checkIssuer(paths.project) : null;
      const curated = await prepareProject(paths.project, scenario.path, scenario.edit, host, issuer?.requirement);
      const markdownFile = join(directory, 'HANDOFF.md');
      const markdownStart = performance.now();
      await write(directory, 'HANDOFF.md', baseline);
      let markdownMs = performance.now() - markdownStart;
      let edits = 1;
      const earlierCheck = scenario.edit === 'stale-ci' ? await observeSyntheticCi(checkout) : null;
      const gitStarted = performance.now();
      await changeFixture(checkout, scenario.edit);
      const sharedChangeMs = performance.now() - gitStarted;
      if (scenario.markdown !== baseline) {
        const started = performance.now();
        await write(directory, 'HANDOFF.md', scenario.markdown);
        markdownMs += performance.now() - started;
        edits++;
      }
      const order = index % 2 ? ['markdown', 'project'] : ['project', 'markdown'];
      const expected = oracle.get(scenario.id);
      const row = { id: scenario.id, expected, order,
        sharedPreparationMs: sharedPreparationMs + curated.anchorMs, sharedChangeMs };
      if (scenario.path === check) {
        const { job, status, revision } = earlierCheck ?? await observeSyntheticCi(checkout);
        await issuer.attest({ job, status, revision });
        row.syntheticCi = { job, status, matchesCheckout: revision === git(checkout, 'rev-parse', 'HEAD') };
      }
      for (const arm of order) {
        const output = join(directory, arm + '-action.txt');
        const fields = arm === 'project'
          ? { input: paths.project, recordId: curated.recordId, output }
          : { input: markdownFile, output };
        row[arm] = arm === 'project'
          ? { preparationMs: curated.preparationMs, curationMs: curated.curationMs, edits: curated.edits }
          : { preparationMs: 0, curationMs: markdownMs, edits };
        row[arm].resume = await launched(arm, fields, expected);
      }
      cases.push(row);
    }
    return { version: 'checkout-controls/1', cases, measurement: {
      unit: 'ms',
      preparation: 'Local enrollment and shared Git setup. Markdown requires no enrollment.',
      timing: 'Scripted machine wall time. Each arm resumes in a fresh process; OS caches remain.',
      humanEffort: null, humanTaskSuccess: null,
      release: 'No external recipient or release grant is exercised. Action artifact disclosure counts only the private source marker planted in both briefs.',
      ci: 'The parent runs a named local fixture check. The consumer receives a signed synthetic observation, never a real CI capture.',
      bytes: 'UTF-8 size of each input brief. Project checkout inspection bytes are reported separately.',
      rework: 'No repair is attempted after a wrong action. Rework time is unmeasured.',
    } };
  } finally {
    await rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === script) {
  try {
    const [mode, value, ...extra] = process.argv.slice(2);
    if (!extra.length && mode === '--resume' && ['project', 'markdown'].includes(value)) {
      const chunks = [];
      for await (const chunk of process.stdin) chunks.push(chunk);
      const fields = JSON.parse(Buffer.concat(chunks).toString('utf8'));
      process.stdout.write(JSON.stringify(await freshResume(value, fields)) + '\n');
    } else if (mode === '--help' && value === undefined) {
      process.stdout.write('Set PNEUMA_VERIFIED_BRIDGE and run node bench/checkoutControls.mjs [--case ID].\n');
    } else if (mode === undefined || (mode === '--case' && value && !extra.length)) {
      const report = await checkoutControls({ bridge: process.env.PNEUMA_VERIFIED_BRIDGE, only: value });
      process.stdout.write(JSON.stringify(report, null, 2) + '\n');
    } else {
      throw new Error('Invalid checkout control arguments');
    }
  } catch (error) {
    process.stderr.write('Checkout control failed. ' + error.message + '\n');
    process.exitCode = 1;
  }
}
