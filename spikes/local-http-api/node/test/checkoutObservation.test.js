import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { lstat, mkdir, mkdtemp, readFile, realpath, rm, symlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { promisify } from 'node:util';

import { observeCheckout } from '../src/checkoutObservation.js';

const run = promisify(execFile);
const unknown = /Checkout observation could not be verified/;

async function git(repo, ...args) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^git_/i.test(key)));
  const { stdout } = await run('git', ['-C', repo, ...args], {
    env: {
      ...env, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_AUTHOR_NAME: 'Fixture Writer', GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
      GIT_COMMITTER_NAME: 'Fixture Writer', GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    },
    windowsHide: true,
  });
  return stdout.trim();
}

async function fixture(t, format = 'sha1') {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'checkout-observation-test-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const repo = join(root, 'fixture checkout');
  const scope = join(repo, 'scope');
  const sibling = join(repo, 'neighbor');
  await mkdir(scope, { recursive: true });
  await mkdir(sibling);
  await git(repo, 'init', '--initial-branch=main', '--object-format=' + format);
  await writeFile(join(scope, 'staged.txt'), 'Staging fixture\n');
  await writeFile(join(scope, 'unstaged.txt'), 'Working fixture\n');
  await writeFile(join(scope, 'removed.txt'), 'Removal fixture\n');
  await writeFile(join(sibling, 'foreign.txt'), 'Other scope fixture\n');
  await writeFile(join(repo, '.gitignore'), '*.hidden\n');
  await git(repo, 'add', '--', '.');
  await git(repo, 'commit', '-m', 'Initial synthetic checkout');
  return { root, repo, scope, sibling, commit: await git(repo, 'rev-parse', 'HEAD') };
}

test('returns scoped counts and opaque identifiers with a stable clean result', async t => {
  const { repo, scope, sibling, commit } = await fixture(t);
  const clean = await observeCheckout(scope, commit);
  assert.deepEqual(clean.status, {
    commit, branch: 'main', detached: false, staged: 0, unstaged: 0, untracked: 0, upstream: null,
  });
  assert.match(clean.worktree, /^sha256:[a-f0-9]{64}$/u);
  assert.match(clean.digest, /^sha256:[a-f0-9]{64}$/u);
  assert.deepEqual(await observeCheckout(scope, commit), clean);

  await writeFile(join(sibling, 'foreign.txt'), 'Unrelated staged change\n');
  await git(repo, 'add', '--', 'neighbor/foreign.txt');
  await writeFile(join(sibling, 'outside-only.txt'), 'Unrelated new file\n');
  assert.deepEqual(await observeCheckout(scope, commit), clean);
  assert.notEqual((await observeCheckout(repo, commit)).digest, clean.digest);

  await writeFile(join(scope, 'staged.txt'), 'Stage this replacement\n');
  await git(repo, 'add', '--', 'scope/staged.txt');
  await writeFile(join(scope, 'staged.txt'), 'Edit after staging\n');
  await writeFile(join(scope, 'unstaged.txt'), 'Edited original\n');
  await rm(join(scope, 'removed.txt'));
  await writeFile(join(scope, 'a new file.txt'), 'New material\n');
  await writeFile(join(scope, 'skip.hidden'), 'Ignored material\n');
  const indexPath = join(repo, '.git', 'index');
  const index = await readFile(indexPath);
  const dirty = await observeCheckout(scope, commit);
  assert.deepEqual(dirty.status, { ...clean.status, staged: 1, unstaged: 3, untracked: 1 });
  assert.equal(dirty.worktree, clean.worktree);
  assert.notEqual(dirty.digest, clean.digest);
  assert.deepEqual(await readFile(indexPath), index);
  assert.doesNotMatch(JSON.stringify(dirty), /staged\.txt|foreign\.txt|a new file|fixture checkout|New material/);
});

test('each dirty category invalidates the digest even if the counts stay constant', async t => {
  const { repo, scope, commit } = await fixture(t);
  await writeFile(join(scope, 'staged.txt'), 'First staged version\n');
  await git(repo, 'add', '--', 'scope/staged.txt');
  await writeFile(join(scope, 'unstaged.txt'), 'First working edit\n');
  await writeFile(join(scope, 'new.txt'), 'First new file\n');
  let before = await observeCheckout(scope, commit);
  async function recheck() {
    const after = await observeCheckout(scope, commit);
    assert.deepEqual(after.status, before.status);
    assert.notEqual(after.digest, before.digest);
    before = after;
  }
  await writeFile(join(scope, 'staged.txt'), 'Different staged version\n');
  await git(repo, 'add', '--', 'scope/staged.txt');
  await recheck();
  await writeFile(join(scope, 'unstaged.txt'), 'Different working edit\n');
  await recheck();
  await writeFile(join(scope, 'new.txt'), 'Different untracked contents\n');
  await recheck();
});

test('linked worktree identity is distinct and branch switches change the digest at one commit', async t => {
  const { root, repo, scope, commit } = await fixture(t);
  const original = await observeCheckout(scope, commit);
  await git(repo, 'switch', '-c', 'second-branch');
  const branch = await observeCheckout(scope, commit);
  assert.equal(branch.worktree, original.worktree);
  assert.equal(branch.status.branch, 'second-branch');
  assert.notEqual(branch.digest, original.digest);
  const linked = join(root, 'linked fixture');
  await git(repo, 'worktree', 'add', '--detach', linked, commit);
  const detached = await observeCheckout(join(linked, 'scope'), commit);
  assert.equal(detached.status.branch, null);
  assert.equal(detached.status.detached, true);
  assert.equal(detached.status.upstream, null);
  assert.notEqual(detached.worktree, original.worktree);
  assert.notEqual(detached.digest, original.digest);
  assert.deepEqual(await observeCheckout(join(linked, 'scope'), commit), detached);
});

test('only the local tracking ref supplies ahead and behind counts', async t => {
  const { repo, scope, commit } = await fixture(t);
  await git(repo, 'config', 'remote.fixture.url', join(repo, 'unavailable-fixture'));
  await git(repo, 'config', 'remote.fixture.fetch', '+refs/heads/*:refs/remotes/fixture/*');
  await git(repo, 'config', 'branch.main.remote', 'fixture');
  await git(repo, 'config', 'branch.main.merge', 'refs/heads/main');
  assert.equal((await observeCheckout(scope, commit)).status.upstream, null);
  await git(repo, 'update-ref', 'refs/remotes/fixture/main', commit);
  assert.deepEqual((await observeCheckout(scope, commit)).status.upstream,
    { ahead: 0, behind: 0, freshness: 'local-tracking-ref' });
  const tree = await git(repo, 'rev-parse', 'HEAD^{tree}');
  const remote = await git(repo, 'commit-tree', tree, '-p', commit, '-m', 'Local tracking fixture');
  await git(repo, 'update-ref', 'refs/remotes/fixture/main', remote);
  await git(repo, 'commit', '--allow-empty', '-m', 'Local work fixture');
  const latest = await git(repo, 'rev-parse', 'HEAD');
  assert.deepEqual((await observeCheckout(scope, latest)).status.upstream,
    { ahead: 1, behind: 1, freshness: 'local-tracking-ref' });
  await assert.rejects(observeCheckout(scope, commit), unknown);
  await assert.rejects(observeCheckout(scope, 'main'), unknown);
});

test('status skips configured programs and publication-sensitive filter configuration is refused', async t => {
  const { repo, scope, commit } = await fixture(t);
  const marker = join(repo, 'program-ran.txt');
  const guard = 'touch program-ran.txt';
  await git(repo, 'config', 'core.fsmonitor', guard);
  await git(repo, 'config', 'diff.external', guard);
  await git(repo, 'config', 'diff.fixture.textconv', guard);
  await git(repo, 'config', 'diff.fixture.command', guard);
  await git(repo, 'config', 'core.hooksPath', 'fixture-hooks');
  await writeFile(join(repo, '.gitattributes'), '*.txt diff=fixture\n');
  await writeFile(join(scope, 'unstaged.txt'), 'Changed fixture\n');
  const observed = await observeCheckout(scope, commit);
  assert.equal(observed.status.unstaged, 1);
  await assert.rejects(lstat(marker), { code: 'ENOENT' });
  await git(repo, 'config', 'filter.fixture.clean', guard);
  await writeFile(join(repo, '.gitattributes'), '*.txt filter=fixture\n');
  await assert.rejects(observeCheckout(scope, commit), unknown);
  await assert.rejects(lstat(marker), { code: 'ENOENT' });
});

test('unsafe repository state and inherited Git overrides fail closed or are ignored', async t => {
  const { root, repo, scope, commit } = await fixture(t, 'sha256');
  const foreign = await fixture(t, 'sha256');
  const variables = {
    GIT_DIR: join(foreign.repo, '.git'), GIT_WORK_TREE: foreign.repo,
    GIT_INDEX_FILE: join(foreign.repo, '.git', 'index'),
    GIT_CONFIG_COUNT: '1', GIT_CONFIG_KEY_0: 'core.fsmonitor', GIT_CONFIG_VALUE_0: 'unavailable-fixture',
  };
  const prior = Object.entries(variables).map(([key, value]) => {
    const old = process.env[key];
    process.env[key] = value;
    return [key, old];
  });
  try {
    assert.equal((await observeCheckout(scope, commit)).status.commit, commit);
    await assert.rejects(observeCheckout(root, commit), unknown);
  } finally {
    for (const [key, value] of prior) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
  await git(repo, 'update-index', '--assume-unchanged', 'scope/unstaged.txt');
  await assert.rejects(observeCheckout(scope, commit), unknown);
  await git(repo, 'update-index', '--no-assume-unchanged', 'scope/unstaged.txt');
  await git(repo, 'config', 'include.path', 'missing-fixture-config');
  await assert.rejects(observeCheckout(scope, commit), unknown);
});

test('directory links that escape the requested checkout are refused', async t => {
  const { scope, commit } = await fixture(t);
  const foreign = await fixture(t);
  const type = process.platform === 'win32' ? 'junction' : 'dir';
  await symlink(foreign.scope, join(scope, 'other'), type);
  await assert.rejects(observeCheckout(join(scope, 'other'), commit), unknown);
});


test('refuses alternate object stores and scoped links to other repositories', async t => {
  const { repo, scope, commit } = await fixture(t);
  const foreign = await fixture(t);
  const alternate = join(repo, '.git', 'objects', 'info', 'alternates');
  await writeFile(alternate, join(foreign.repo, '.git', 'objects') + '\n');
  await assert.rejects(observeCheckout(scope, commit), unknown);
  await rm(alternate);
  await git(repo, 'update-index', '--add', '--cacheinfo', '160000,' + foreign.commit + ',scope/dependency');
  await assert.rejects(observeCheckout(scope, commit), unknown);
});

test('a change during a linked inspection invalidates the whole observation', async t => {
  const { scope, commit } = await fixture(t);
  await assert.rejects(observeCheckout(scope, commit, async () => {
    await writeFile(join(scope, 'unstaged.txt'), 'changed during observation');
  }));
});
