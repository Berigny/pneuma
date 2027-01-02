// Local observations for the enrolled checkout. Keep replayable check receipts
// separate from owner statements. Never collect diffs, terminal output or chat.
import { createHash, createHmac, randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { readdir } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { readPrivate, unlockHost, writeNew } from './projectAccess.js';

const source = dirname(import.meta.dirname);
const prefix = 'spikes/local-http-api/node/';
const tests = ['test/projectCapture.test.js', 'test/projectResume.test.js'];
const files = ['package.json', 'src/projectCapture.js', 'src/projectResume.js', ...tests];
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) =>
  ['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR'].includes(k.toUpperCase())));
const fail = () => { throw new Error('Cannot verify local development receipt'); };

// Compare exact Git blobs. Never run programs selected by a checkout.
function matchesRevision(directory, commit) {
  const result = spawnSync(process.platform === 'win32' ? 'git.exe' : 'git',
    ['--no-replace-objects', '-C', directory, 'ls-tree', '-rz', commit, '--', ...files.map(f => prefix + f)],
    { cwd: dirname(process.execPath), windowsHide: true, timeout: 10000, encoding: 'utf8',
      env: { ...env, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_ALLOW_PROTOCOL: '', GIT_NO_LAZY_FETCH: '1', GIT_TERMINAL_PROMPT: '0' } });
  if (result.status !== 0) fail();
  const objects = new Set(result.stdout.split('\0'));
  return files.every(file => {
    const bytes = readFileSync(join(source, file));
    const oid = createHash(commit.length === 40 ? 'sha1' : 'sha256')
      .update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
    return objects.has('100644 blob ' + oid + '\t' + prefix + file);
  });
}

function runChecks() {
  const result = spawnSync(process.execPath, ['--test', '--test-reporter=tap', ...tests], {
    cwd: source, env, encoding: 'utf8', timeout: 60000, windowsHide: true, maxBuffer: 1024 * 1024,
  });
  if (result.error || result.signal || ![0, 1].includes(result.status)) fail();
  const count = key => {
    const hits = [...result.stdout.matchAll(new RegExp('^# ' + key + ' (\\d+)\\r?$', 'gm'))];
    if (hits.length !== 1) fail();
    return Number(hits[0][1]);
  };
  const total = count('tests');
  const passed = count('pass');
  return { outcome: result.status === 0 && total > 0 && total === passed && !count('skipped')
    && !count('todo') && !count('cancelled') && !count('fail') ? 'passed' : 'failed', total, passed };
}

export async function observeDevelopment(options, project, { rerun = false } = {}) {
  const access = await unlockHost(options.stateDir, options.credentialPath);
  const commit = project.brief.commit;
  const stamp = payload => createHmac('sha256', Buffer.from(access.sessionId, 'hex'))
    .update('development/1\0').update(JSON.stringify(payload)).digest('hex');
  const guard = async () => { await project.guard(); await access.check(); };
  await guard();
  const name = 'development-' + commit + '-';
  const receipts = (await readdir(options.stateDir)).filter(f => f.startsWith(name)).sort();
  const previous = receipts.at(-1);
  let last;
  if (previous) {
    const { data } = await readPrivate(join(options.stateDir, previous), 2048);
    const { payload, tag } = JSON.parse(data);
    if (tag !== stamp(payload) || payload.commit !== commit || previous !== name + payload.id) fail();
    last = payload;
  }
  const suite = 'project-capture-resume/1';
  if (!rerun && last?.suite === suite && last.runtime === process.version && last.outcome !== 'unmatched') {
    await guard();
    return { ...last, cached: true };
  }
  const matches = matchesRevision(options.directory, commit);
  if (!matches && !rerun && last?.outcome === 'unmatched' && last.runtime === process.version && last.suite === suite) {
    await guard();
    return { ...last, cached: true };
  }
  const observation = matches ? runChecks() : { outcome: 'unmatched', total: 0, passed: 0 };
  const at = Date.now();
  if (last && last.at >= at) fail();
  const id = String(at).padStart(16, '0') + '-' + randomBytes(8).toString('hex');
  const payload = { id, at, commit, suite, runtime: process.version, ...observation };
  await guard();
  await writeNew(join(options.stateDir, name + id), JSON.stringify({ payload, tag: stamp(payload) }));
  await guard();
  return { ...payload, cached: false };
}

// A trial always starts with new disposable state. Keep only anonymous
// outcome counters. The trial runs on the installed harness, never as CI.
export async function developmentSession(options, project, mode) {
  if (mode === 'history') {
    const access = await unlockHost(options.stateDir, options.credentialPath);
    const recent = (await readdir(options.stateDir)).filter(f => f.startsWith('trial-')).sort().reverse().slice(0, 10);
    const trials = [];
    for (const name of recent) {
      const { data } = await readPrivate(join(options.stateDir, name), 16384);
      const { trial, tag } = JSON.parse(data);
      if (name !== 'trial-' + trial.receipt || tag !== createHmac('sha256', Buffer.from(access.sessionId, 'hex'))
        .update('development-trial/1\0').update(JSON.stringify(trial)).digest('hex')) fail();
      trials.push(trial);
    }
    await project.guard();
    await access.check();
    return { currentCommit: project.brief.commit, trials };
  }
  const receipt = await observeDevelopment(options, project, { rerun: mode === 'check' || mode === 'trial' });
  if (mode !== 'trial') return { receipt, brief: project.brief };
  const { cases } = await import('../bench/handoffCases.mjs');
  const { practicalHandoff } = await import('../bench/practicalHandoff.mjs');
  const result = await practicalHandoff(cases, { bridge: options.bridge });
  const rows = result.cases.flatMap(row => ['project', 'markdown'].map(arm => {
    const { curation, resume } = row[arm];
    const ok = curation.status === 'ok' && resume?.action === 'correct' && resume.decisionMatches
      && resume.missedCommitments === 0 && resume.unexpectedCommitments === 0;
    return { task: row.id, arm, ok: Boolean(ok), edits: curation.completedEdits,
      curationMs: Math.round(curation.wallMs), action: resume?.action ?? 'unmeasured',
      firstMs: resume?.firstCorrectActionMs == null ? null : Math.round(resume.firstCorrectActionMs),
      missed: resume?.missedCommitments ?? null, extra: resume?.unexpectedCommitments ?? null };
  }));
  const trial = { version: result.version, at: Date.now(), commit: receipt.commit, receipt: receipt.id,
    passed: rows.length === 8 && rows.every(r => r.ok), rows };
  const access = await unlockHost(options.stateDir, options.credentialPath);
  const tag = createHmac('sha256', Buffer.from(access.sessionId, 'hex'))
    .update('development-trial/1\0').update(JSON.stringify(trial)).digest('hex');
  await project.guard();
  await access.check();
  await writeNew(join(options.stateDir, 'trial-' + receipt.id), JSON.stringify({ trial, tag }));
  return { receipt, trial };
}
