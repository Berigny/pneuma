import { test } from 'node:test';
import assert from 'node:assert/strict';
import { generateKeyPairSync, sign } from 'node:crypto';
import { mkdtemp, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { checkMessage, pinCheck, checkResult, requireFreshChecks } from '../src/projectChecks.js';
import { createCheckoutFixture } from '../bench/checkoutControls.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';
import { linkArtifact, inspectCheckout } from '../src/checkoutReview.js';
import { grantResume, pairClient, resumeForHost } from '../src/projectProposal.js';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
const check = { repository: 'fixture/test', job: 'rust', test: 'export::delimiter' };

async function authority(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'signed-checks-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const file = join(root, 'fixture-access');
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const publish = key => writeFile(file + '.checks.pub', key.export({ type: 'spki', format: 'der' }), { mode: 0o600 });
  await publish(publicKey);
  const write = async (commit, edit = () => {}, after = () => {}) => {
    const issued = Date.now();
    const payload = { workflow: '.github/workflows/ci.yml', repository: check.repository, issued,
      expires: issued + 60000, conclusion: 'success', reportDigest: '1'.repeat(64), report: {
        format: 'pneuma-test-report/0', commit, job: check.job, run: '123', tests: [{ id: check.test, result: 'ok' }],
      } };
    edit(payload);
    const signature = sign(null, checkMessage(payload), privateKey).toString('base64url');
    after(payload);
    await writeFile(file + '.checks', JSON.stringify({ payload, signature }), { mode: 0o600 });
  };
  return { root, file, publish, write };
}

test('only signed, fresh, successful, exact named tests count on the committed tree', async t => {
  const { file, write, publish } = await authority(t);
  const pin = await pinCheck(file, check);
  const commit = 'a'.repeat(40);
  const read = (status = { staged: 0, unstaged: 0, untracked: 0 }) => checkResult(file, pin, commit, status);
  assert.ok((await read()).requiredCheck);
  await write(commit);
  assert.equal((await read()).checked.test, check.test);
  for (const dirty of ['staged', 'unstaged', 'untracked']) assert.ok((await read({ [dirty]: 1 })).requiredCheck);
  assert.throws(() => requireFreshChecks([{ checked: { expires: 0 } }]));
  for (const edit of [
    p => p.report.job = 'different', p => p.workflow += '.other', p => p.repository += '2',
    p => p.report.tests[0].id += '_other', p => p.report.tests[0].result = 'ignored',
    p => p.report.tests.push({ id: check.test, result: 'failed' }), p => p.report.tests = [],
    p => p.conclusion = 'failure', p => p.issued += 30000, p => p.expires += 900000,
    p => p.expires = 0, p => p.reportDigest = 'unverified', p => p.report.run = 123,
  ]) {
    await write(commit, edit);
    assert.ok((await read()).requiredCheck);
  }
  await write('b'.repeat(40));
  assert.equal((await read()).requiredCheck, 'different-revision');
  await write(commit, undefined, p => p.report.run = '234');
  assert.equal((await read()).requiredCheck, 'unverified-report');
  await write(commit);
  await publish(generateKeyPairSync('ed25519').publicKey);
  assert.equal((await read()).requiredCheck, 'changed-verifier');
});

test('a new signed receipt invalidates a reviewed excerpt even if the new job also passed',
  { skip: !bridge, timeout: 180000 }, async t => {
    const { root, write } = await authority(t);
    const { project } = await createCheckoutFixture(root, bridge);
    const options = { ...project, clientPath: join(root, 'client') };
    await enrollProject(options);
    const open = () => openProject(options);
    await (await open()).change({ action: 'record', kind: 'decision', source: 'ADR-7', text: 'Use a comma.' });
    const host = await open();
    const { recordId } = host.brief.decisions[0];
    await linkArtifact(options, host, recordId, { path: 'src/feed.txt', requiresCheck: true, check });
    await pairClient(options, host);
    await assert.rejects(grantResume(options, host, [recordId], async () => true));
    await write(host.brief.commit);
    const row = (await inspectCheckout(options, await open())).impact[0];
    assert.equal(row.checked.run, '123');
    assert.equal(row.state, 'unchanged');
    await grantResume(options, host, [recordId], async body => !body.project_impact);
    await write(host.brief.commit, p => p.report.run = '124');
    await assert.rejects(resumeForHost(options, await open()));
  });
