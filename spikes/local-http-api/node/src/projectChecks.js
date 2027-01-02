// A separate verifier attests a bounded extract of a named job report.
// The host has a public key only. No repository-selected paths or programs.
import { createHash, createPublicKey, verify } from 'node:crypto';
import { readPrivate } from './projectAccess.js';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const refuse = () => { throw new Error('Check attestation unavailable'); };
const lifetime = 15 * 60 * 1000;

async function authority(credentialPath) {
  const { data } = await readPrivate(credentialPath + '.checks.pub', 256);
  const key = createPublicKey({ key: data, type: 'spki', format: 'der' });
  if (key.asymmetricKeyType !== 'ed25519') refuse();
  return { key, pin: sha(data) };
}

export async function pinCheck(credentialPath, { repository, job, test }) {
  if (![repository, job, test].every(s => typeof s === 'string')
      || !/^[a-zA-Z0-9_.-]{1,80}\/[a-zA-Z0-9_.-]{1,80}$/.test(repository)
      || !/^[a-zA-Z0-9_-]{1,80}$/.test(job)
      || !/^[\x20-\x7e]{1,400}$/.test(test) || test.trim() !== test) refuse();
  return { repository, job, test, pin: (await authority(credentialPath)).pin };
}

export function checkMessage(payload) {
  return Buffer.from('project-check/1\0' + JSON.stringify(payload));
}

export async function checkResult(credentialPath, requirement, commit, status) {
  const hold = reason => ({ requiredCheck: reason });
  if (!requirement) return hold('unconfirmed-at-current-revision');
  try {
    const { key, pin } = await authority(credentialPath);
    if (requirement.pin !== pin) return hold('changed-verifier');
    const { data } = await readPrivate(credentialPath + '.checks', 65536);
    const { payload, signature } = JSON.parse(data);
    if (typeof signature !== 'string' || !verify(null, checkMessage(payload), key, Buffer.from(signature, 'base64url'))) {
      return hold('unverified-report');
    }
    const { workflow, repository, issued, expires, conclusion, report, reportDigest } = payload;
    if (repository !== requirement.repository || workflow !== '.github/workflows/ci.yml'
        || report.format !== 'pneuma-test-report/0' || report.job !== requirement.job
        || typeof report.run !== 'string' || !/^[1-9][0-9]{0,19}$/.test(report.run)
        || !/^[a-f0-9]{64}$/.test(reportDigest) || typeof reportDigest !== 'string'
        || !Array.isArray(report.tests)) return hold('different-report');
    if (report.commit !== commit) return hold('different-revision');
    const now = Date.now();
    if (!Number.isSafeInteger(issued) || !Number.isSafeInteger(expires) || issued > now
        || expires <= now || expires - issued > lifetime) return hold('expired-or-invalid-time');
    if (conclusion !== 'success') return hold('unsuccessful-run-or-job');
    const cases = report.tests.filter(row => row.id === requirement.test && !['skipped', 'ignored'].includes(row.result));
    if (!cases.length) return hold('named-test-missing');
    if (cases.some(row => row.result !== 'ok')) return hold('named-test-failed');
    // Even an otherwise unrelated working edit is outside the tested tree.
    if (status.staged !== 0 || status.unstaged !== 0 || status.untracked !== 0) return hold('uncommitted-checkout');
    return { checked: { run: report.run, job: report.job, test: requirement.test, commit,
      reportDigest, expires, receiptDigest: sha(data) } };
  } catch {
    return hold('unconfirmed-at-current-revision');
  }
}

export function requireFreshChecks(impact) {
  if (impact.some(row => row.checked && row.checked.expires <= Date.now())) refuse();
}
