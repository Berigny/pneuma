// Measure one linked decision across a fixed depth of unchanged history.
// Each invocation owns only its disposable synthetic checkout and vault.
import { execFileSync } from 'node:child_process';
import { mkdtemp, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createCheckoutFixture } from './checkoutControls.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';
import { inspectCheckout, linkArtifact } from '../src/checkoutReview.js';

const root = await mkdtemp(join(await realpath(tmpdir()), 'checkout-depth-'));
try {
  const { project } = await createCheckoutFixture(root, process.env.PNEUMA_VERIFIED_BRIDGE);
  const env = Object.fromEntries(Object.entries(process.env).filter(([name]) =>
    ['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR'].includes(name.toUpperCase())));
  Object.assign(env, { GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1',
    GIT_ALLOW_PROTOCOL: '', GIT_AUTHOR_NAME: 'Fixture', GIT_COMMITTER_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_DATE: '2026-12-01T01:00:00Z', GIT_COMMITTER_DATE: '2026-12-01T01:00:00Z' });
  const git = (...args) => execFileSync('git', args, { cwd: project.directory, env, encoding: 'utf8',
    windowsHide: true, timeout: 10000 }).trim();
  await enrollProject(project);
  await (await openProject(project)).change({ action: 'record', kind: 'decision',
    source: 'ADR-3', text: 'Export the sample feed with commas.' });
  const owner = await openProject(project);
  const { recordId } = owner.brief.decisions[0];
  await linkArtifact(project, owner, recordId, { path: 'src/feed.txt' });
  const tree = git('rev-parse', 'HEAD^{tree}');
  let parent = owner.brief.commit;
  for (let i = 0; i < 32; i++) parent = git('commit-tree', tree, '-p', parent, '-m', 'Fixture advance');
  git('update-ref', 'HEAD', parent, owner.brief.commit);
  const samples = [];
  for (let i = 0; i < 3; i++) {
    const start = performance.now();
    const current = await openProject(project);
    const opened = performance.now();
    const result = await inspectCheckout(project, current);
    const end = performance.now();
    const row = result.impact[0];
    if (result.status.commit !== parent || row?.recordId !== recordId || row.state !== 'unchanged'
      || row.sourceCommit !== owner.brief.commit) throw new Error('Wrong decision on deep history');
    samples.push({ totalMs: Math.round(end - start), inspectionMs: Math.round(end - opened) });
  }
  console.log(JSON.stringify({ depth: 32, commit: parent, samples }));
} finally {
  await rm(root, { recursive: true, force: true, maxRetries: 4 });
}
