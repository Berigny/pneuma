// Local owner links are private, version-specific hints. Only the rule engine
// classifies applicability. No path is accepted from a worker or a source label.
import { createHmac, createCipheriv, createDecipheriv, randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { unlockHost, readPrivate, writeNew } from './projectAccess.js';
import { observeCheckout } from './checkoutObservation.js';
import { pinCheck, checkResult, requireFreshChecks } from './projectChecks.js';
import { linkedChange } from './linkedChanges.js';

const refuse = () => { throw Error('Checkout unavailable or changed. Review the project again.'); };
const visible = brief => [...brief.decisions, ...brief.open, ...brief.conflicts];
const keyFor = (access, label) => createHmac('sha256', Buffer.from(access.sessionId, 'hex'))
  .update('checkout-link/1\0' + label).digest();

function location(options, access, row) {
  const binding = JSON.stringify([row.recordId, row.commit]);
  return { file: join(options.stateDir, keyFor(access, binding).toString('hex') + '.link'),
    key: keyFor(access, 'content'), aad: Buffer.from(binding) };
}

export async function linkArtifact(options, project, recordId, { path, requiresCheck = false, check }) {
  const row = visible(project.brief).find(item => item.recordId === recordId);
  if (typeof requiresCheck !== 'boolean' || !row || row.commit !== project.brief.commit || typeof path !== 'string' || Buffer.byteLength(path) > 512) refuse();
  const access = await unlockHost(options.stateDir, options.credentialPath);
  const { file, key, aad } = location(options, access, row);
  await project.guard();
  const observation = await linkedChange(options.directory, row.commit, row.commit, path);
  if (observation.kind !== 'unchanged' || observation.dirty) refuse();
  const requirement = check === undefined ? undefined : await pinCheck(options.credentialPath, check);
  if (requirement && !requiresCheck) refuse();
  const iv = randomBytes(12);
  const cipher = createCipheriv('aes-256-gcm', key, iv);
  cipher.setAAD(aad);
  const data = Buffer.concat([iv, cipher.update(JSON.stringify({ path, requiresCheck, requirement }), 'utf8'), cipher.final(), cipher.getAuthTag()]);
  await project.guard();
  await access.check();
  await writeNew(file, data);
}

async function observationFor(options, access, row, commit) {
  const { file, key, aad } = location(options, access, row);
  let data;
  try {
    ({ data } = await readPrivate(file, 2048));
  } catch (e) {
    if (e.code === 'ENOENT') return { kind: 'unlinked', dirty: false };
    throw e;
  }
  const decipher = createDecipheriv('aes-256-gcm', key, data.subarray(0, 12));
  decipher.setAAD(aad);
  decipher.setAuthTag(data.subarray(-16));
  const { path, requiresCheck, requirement } = JSON.parse(Buffer.concat([
    decipher.update(data.subarray(12, -16)), decipher.final(),
  ]).toString('utf8'));
  if (typeof requiresCheck !== 'boolean') refuse();
  return { ...await linkedChange(options.directory, row.commit, commit, path), requiresCheck, requirement };
}

function decide(bridge, facts) {
  if (!facts.length) return [];
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) =>
    ['SYSTEMROOT', 'WINDIR', 'TMP', 'TEMP', 'TMPDIR'].includes(k.toUpperCase())));
  const result = spawnSync(bridge, ['--project-impact'], {
    input: JSON.stringify(facts), cwd: dirname(bridge), env, windowsHide: true,
    encoding: 'utf8', timeout: 10000, maxBuffer: 131072,
  });
  if (result.status !== 0) refuse();
  const decisions = JSON.parse(result.stdout);
  if (!Array.isArray(decisions) || decisions.length !== facts.length ||
      decisions.some(row => !['review', 'blocked', 'unchanged', 'insufficient'].includes(row.state)
        || !row.reason || !row.ruleVersion || !row.resolve)) refuse();
  return decisions;
}

// The private fingerprint is never part of a resume, including owner JSON.
export async function checkoutSnapshot(options, project, rows) {
  await project.guard();
  const access = await unlockHost(options.stateDir, options.credentialPath);
  const { commit, conflicts, omitted } = project.brief;
  const blocked = conflicts.length > 0 || omitted.invalid > 0 || omitted.budget > 0;
  const observations = [];
  const { status, digest, worktree } = await observeCheckout(options.directory, commit, async () => {
    // Limit concurrent Git processes even when the owner has many links.
    for (let i = 0; i < rows.length; i += 2) {
      observations.push(...await Promise.all(rows.slice(i, i + 2)
        .map(row => observationFor(options, access, row, commit))));
    }
  });
  const facts = observations.map(({ kind, dirty }) => ({ kind, dirty, blocked }));
  const decisions = decide(options.bridge, facts);
  const changes = rows.map(({ recordId, commit: sourceCommit }, i) => ({
    recordId, sourceCommit, advanced: commit !== sourceCommit,
    linkedInput: facts[i].kind, dirty: facts[i].dirty,
  }));
  const checks = await Promise.all(observations.map(row => row.requiresCheck
    ? row.dirty ? { requiredCheck: 'dirty-linked-input' }
      : checkResult(options.credentialPath, row.requirement, commit, status)
    : {}));
  const impact = changes.map(({ recordId, sourceCommit, linkedInput }, i) => ({
    recordId, sourceCommit, scope: linkedInput === 'unlinked' ? 'declaration-only' : 'one-tracked-input',
    ...decisions[i],
    // Current named CI evidence is a separate question. No local observation supplies it.
    ...checks[i],
  }));
  await access.check();
  await project.guard();
  requireFreshChecks(impact);
  const fingerprint = keyFor(access, JSON.stringify([worktree, digest, observations, impact])).toString('hex');
  return { fingerprint, status, changes, impact };
}

export async function inspectCheckout(options, project) {
  const rows = visible(project.brief);
  try {
    const { status, changes, impact } = await checkoutSnapshot(options, project, rows.slice(0, 16));
    return { status, changes, impact, omitted: rows.length - impact.length, excluded: project.brief.omitted };
  } catch {
    // Only the local view can report unknown. The grant path must refuse.
    await project.guard();
    return { status: { commit: project.brief.commit, observation: 'unknown' }, changes: [], impact: [],
      omitted: rows.length, excluded: project.brief.omitted };
  }
}

export function sinceHandoff(project, report) {
  const { status, impact, omitted } = report;
  if (status.observation === 'unknown') {
    return '## Since last handoff\nCheckout evidence unknown. Recheck before acting. Items withheld ' + omitted + '.';
  }
  const header = '\n## Since last handoff\n' + status.commit.slice(0, 12) +
    ' · staged ' + status.staged + ' · unstaged ' + status.unstaged + ' · untracked ' + status.untracked;
  const lines = impact.map(row => '\n- ' + visible(project.brief).find(item => item.recordId === row.recordId).id + ' from ' + row.sourceCommit.slice(0, 12)
    + ' · ' + row.state + ' (' + row.reason + ') · ' + row.resolve
    + (row.requiredCheck ? ' · obtain the named check at this commit before acting (' + row.requiredCheck + ')' : '')
    + (row.checked ? ' · named check passed in run ' + row.checked.run : ''));
  const summary = header + lines.join('') + '\nAdditional inputs omitted ' + omitted + '. Local observations only.';
  const body = project.markdown();
  if (Buffer.byteLength(body + summary) <= 8192) return body + summary;
  return header + '\nBrief exceeds the combined limit. Review resume json and impact separately before acting.';
}
