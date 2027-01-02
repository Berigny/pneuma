import assert from 'node:assert/strict';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import { mkdtemp, realpath, rm, writeFile, readdir, readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { changeFixture, createCheckoutFixture } from '../bench/checkoutControls.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';
import { grantResume, pairClient, resumeForHost, cancel } from '../src/projectProposal.js';
import { inspectCheckout, linkArtifact, sinceHandoff } from '../src/checkoutReview.js';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
const integration = { skip: !bridge, timeout: 180000 };
const path = 'src/feed.txt';

async function setup(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'linked-review-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const { project } = await createCheckoutFixture(root, bridge);
  const options = { ...project, clientPath: join(root, 'assistant') };
  const open = () => openProject(options);
  await enrollProject(options);
  await (await open()).change({ action: 'record', kind: 'decision', source: 'ADR-3',
    text: 'Use a comma as the feed delimiter.' });
  const current = await open();
  const { recordId, id } = current.brief.decisions[0];
  await pairClient(options, current);
  return { options, current, id, recordId, root, open };
}

test('ancestor remains historical after unrelated and linked edits, then withdrawal', integration, async t => {
  const { options, current, id, recordId, open } = await setup(t);
  assert.equal((await inspectCheckout(options, current)).impact[0].reason, 'unlinked');
  await assert.rejects(linkArtifact(options, current, recordId, { path: '../feed.txt' }));
  await linkArtifact(options, current, recordId, { path });
  await assert.rejects(linkArtifact(options, current, recordId, { path }));
  const file = (await readdir(options.stateDir)).find(name => name.endsWith('.link'));
  assert.ok(!(await readFile(join(options.stateDir, file))).includes(path));
  for (const [edit, state, reason] of [['unrelated', 'unchanged', 'unchanged'], ['edit', 'review', 'changed']]) {
    await changeFixture(options.directory, edit);
    const reopened = await open();
    const result = await inspectCheckout(options, reopened);
    assert.deepEqual(reopened.brief.decisions, current.brief.decisions);
    assert.equal(result.changes[0].advanced, true);
    assert.equal(result.impact[0].state, state);
    assert.equal(result.impact[0].reason, reason);
    assert.equal(result.impact[0].sourceCommit, current.brief.commit);
    assert.match(sinceHandoff(reopened, result), /Since last handoff/);
  }
  const fresh = await open();
  await assert.rejects(grantResume(options, fresh, [recordId], async () => true));
  let preview;
  await grantResume(options, fresh, [recordId], async body => { preview = body; return true; }, { includeCheckout: true });
  const release = await resumeForHost(options, await open());
  assert.deepEqual(release, preview);
  assert.equal(release.project_impact[0].reason, 'changed');
  assert.equal(release.project_changes[0].linkedInput, 'changed');
  assert.equal(release.project_status.commit, fresh.brief.commit);
  assert.ok(!JSON.stringify(release).includes(path));
  assert.ok(!('branch' in release.project_status));
  await assert.rejects(resumeForHost(options, await open()));
  await fresh.change({ action: 'withdraw', id });
  assert.deepEqual((await inspectCheckout(options, await open())).impact, []);
});

test('a paired client cannot reuse a selection across worktrees, review edits or later dirty changes', integration, async t => {
  const { root, options, current, recordId, open } = await setup(t);
  const sibling = { ...options, directory: join(root, 'sibling') };
  execFileSync('git', ['-c', 'core.hooksPath=/dev/null', 'worktree', 'add', '-q', '--detach', sibling.directory, 'HEAD'],
    { cwd: options.directory, windowsHide: true });
  await grantResume(options, current, [recordId], async body => !('project_status' in body));
  const other = await openProject(sibling);
  assert.equal(other.brief.commit, current.brief.commit);
  await assert.rejects(resumeForHost(sibling, other));
  await cancel(options, current, 'grant');
  await linkArtifact(options, current, recordId, { path });
  await assert.rejects(grantResume(options, current, [recordId], async () => {
    await changeFixture(options.directory, 'dirty');
    return true;
  }, { includeCheckout: true }));
  await grantResume(options, await open(), [recordId], async body =>
    body.project_impact[0].reason === 'dirty', { includeCheckout: true });
  await writeFile(join(options.directory, path), 'delimiter=pipe\n');
  await assert.rejects(resumeForHost(options, await open()));
  await cancel(options, await open(), 'grant');
});

test('a check dependency remains unconfirmed even with clean inputs, and corrupt links never release', integration, async t => {
  const { options, current, recordId } = await setup(t);
  await linkArtifact(options, current, recordId, { path, requiresCheck: true });
  const report = await inspectCheckout(options, current);
  assert.equal(report.impact[0].state, 'unchanged');
  assert.equal(report.impact[0].requiredCheck, 'unconfirmed-at-current-revision');
  assert.match(sinceHandoff(current, report), /obtain the named check/);
  await assert.rejects(grantResume(options, current, [recordId], async () => true));
  const file = (await readdir(options.stateDir)).find(name => name.endsWith('.link'));
  await writeFile(join(options.stateDir, file), 'fixture');
  assert.equal((await inspectCheckout(options, current)).status.observation, 'unknown');
  await assert.rejects(grantResume(options, current, [recordId], async () => true, { includeCheckout: true }));
});
