import assert from 'node:assert/strict';
import { execFile, spawnSync } from 'node:child_process';
import { cp, mkdir, mkdtemp, realpath, rename, rm, symlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { promisify } from 'node:util';

import { bindProject, resolveProject } from '../src/projectBinding.js';

const run = promisify(execFile);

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

async function fixture(t, hash = 'sha1') {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'project-binding-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const repo = join(root, 'repository space');
  const project = join(repo, 'regions', 'cedar');
  const sibling = join(repo, 'regions', 'cedar-sibling');
  await mkdir(project, { recursive: true });
  await mkdir(sibling);
  await git(repo, 'init', '--initial-branch=main', '--object-format=' + hash);
  await writeFile(join(project, 'note.txt'), 'Cedar fixture\n');
  await writeFile(join(sibling, 'note.txt'), 'Other fixture\n');
  await git(repo, 'add', '--', '.');
  await git(repo, 'commit', '-m', 'Initial fixture');
  return { root, repo, project, sibling, first: await git(repo, 'rev-parse', 'HEAD') };
}

test('one binding survives serialization, branch switches and a registered linked worktree', async t => {
  const { root, repo, project, first } = await fixture(t);
  const enrolled = await bindProject(project);
  assert.equal(enrolled.commit, first);
  const binding = JSON.parse(JSON.stringify(enrolled.binding));
  await git(repo, 'switch', '-c', 'second-branch');
  await git(repo, 'commit', '--allow-empty', '-m', 'Advance enrolled branch');
  const second = await git(repo, 'rev-parse', 'HEAD');
  const resolved = await resolveProject(project, binding);
  assert.equal(resolved.commit, second);
  assert.ok(await resolved.isAncestor(first));
  assert.ok(await resolved.isAncestor(second));

  const linked = join(root, 'linked checkout');
  await git(repo, 'worktree', 'add', '-b', 'linked-branch', linked, second);
  await git(linked, 'commit', '--allow-empty', '-m', 'Advance linked branch');
  const third = await git(linked, 'rev-parse', 'HEAD');
  const linkedProject = join(linked, 'regions', 'cedar');
  const next = await resolveProject(linkedProject, binding);
  assert.equal(next.commit, third);
  assert.ok(await next.isAncestor(second));
  assert.equal(await resolved.isAncestor(third), false);
  assert.deepEqual((await bindProject(linkedProject)).binding.commonDir, binding.commonDir);
  await git(linked, 'switch', '--detach', third);
  assert.equal((await resolveProject(linkedProject, binding)).commit, third);
  const { stdout } = await run(process.execPath, ['--input-type=module', '-e', [
    'const [url, folder, binding, prior] = process.argv.slice(1);',
    'const { resolveProject } = await import(url);',
    'const cut = await resolveProject(folder, JSON.parse(binding));',
    'process.stdout.write(JSON.stringify([cut.commit, await cut.isAncestor(prior)]));',
  ].join('\n'), new URL('../src/projectBinding.js', import.meta.url).href,
  linkedProject, JSON.stringify(binding), second], { windowsHide: true });
  assert.deepEqual(JSON.parse(stdout), [third, true]);
});

test('copies and same-path replacements cannot resume an enrolled project', async t => {
  const { root, repo, project, first } = await fixture(t);
  const { binding } = await bindProject(project);
  const oldRead = await resolveProject(project, binding);
  const copy = join(root, 'copied repository');
  await cp(repo, copy, { recursive: true });
  await assert.rejects(resolveProject(join(copy, 'regions', 'cedar'), binding), /Project binding/);
  await rename(repo, join(root, 'retired repository'));
  await rename(copy, repo);
  assert.equal(await git(repo, 'rev-parse', 'HEAD'), first);
  await assert.rejects(resolveProject(project, binding), /Project binding/);
  assert.equal(await oldRead.isAncestor(first), false);
});

test('siblings and symlinks cannot stand in for the enrolled folder', async t => {
  const { root, repo, project, sibling } = await fixture(t);
  const { binding } = await bindProject(project);
  await assert.rejects(resolveProject(sibling, binding), /Project binding/);
  await assert.rejects(resolveProject(repo, binding), /Project binding/);
  const alias = join(repo, 'redirect');
  const rootAlias = join(root, 'checkout-alias');
  const type = process.platform === 'win32' ? 'junction' : 'dir';
  await symlink(project, alias, type);
  await symlink(repo, rootAlias, type);
  await assert.rejects(resolveProject(alias, binding), /Project binding/);
  await assert.rejects(bindProject(alias), /Project binding/);
  await assert.rejects(resolveProject(join(rootAlias, 'regions', 'cedar'), binding), /Project binding/);
});

test('a copied linked checkout marker has no registered backlink', async t => {
  const { root, repo, project } = await fixture(t);
  const { binding } = await bindProject(project);
  const linked = join(root, 'registered');
  await git(repo, 'worktree', 'add', '-b', 'link', linked);
  const copy = join(root, 'unregistered');
  await cp(linked, copy, { recursive: true });
  await assert.rejects(resolveProject(join(copy, 'regions', 'cedar'), binding), /Project binding/);
});

test('divergent detached history stays divergent even when a replacement says otherwise', async t => {
  const { repo, project, first } = await fixture(t);
  const { binding } = await bindProject(project);
  const tree = await git(repo, 'rev-parse', 'HEAD^{tree}');
  const divergent = await git(repo, 'commit-tree', tree, '-m', 'Independent history');
  await git(repo, 'switch', '--detach', divergent);
  await assert.rejects(resolveProject(project, binding), /Project binding/);
  await git(repo, 'replace', '--graft', divergent, first);
  await git(repo, 'merge-base', '--is-ancestor', first, divergent);
  await assert.rejects(resolveProject(project, binding), /Project binding/);
  await git(repo, 'replace', '-d', divergent);
  await writeFile(join(repo, '.git', 'info', 'grafts'), divergent + ' ' + first + '\n');
  await git(repo, 'merge-base', '--is-ancestor', first, divergent);
  await assert.rejects(resolveProject(project, binding), /Project binding/);
});

test('inherited Git routing and configuration cannot choose a different checkout', async t => {
  const { repo, project, first } = await fixture(t);
  const other = await fixture(t);
  await git(other.repo, 'commit', '--allow-empty', '-m', 'Another current commit');
  const variables = {
    GIT_DIR: join(other.repo, '.git'),
    GIT_COMMON_DIR: join(other.repo, '.git'),
    GIT_WORK_TREE: other.repo,
    GIT_OBJECT_DIRECTORY: join(other.repo, '.git', 'objects'),
    GIT_CONFIG_COUNT: '1',
    GIT_CONFIG_KEY_0: 'core.worktree',
    GIT_CONFIG_VALUE_0: other.repo,
  };
  const original = Object.entries(variables).map(([key, value]) => {
    const prior = process.env[key];
    process.env[key] = value;
    return [key, prior];
  });
  try {
    const { binding, commit } = await bindProject(project);
    assert.equal(commit, first);
    const resolved = await resolveProject(project, binding);
    assert.ok(await resolved.isAncestor(first));
    await assert.rejects(resolveProject(repo, binding), /Project binding/);
  } finally {
    for (const [key, value] of original) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
});

test('accepts full SHA-256 commit IDs and excludes refs, missing objects and tag IDs', async t => {
  const { repo, project, first } = await fixture(t, 'sha256');
  const { binding, commit } = await bindProject(project);
  assert.equal(commit, first);
  assert.match(commit, /^[0-9a-f]{64}$/);
  await git(repo, 'tag', '-a', 'fixture-tag', '-m', 'Fixture tag');
  const tag = await git(repo, 'rev-parse', 'fixture-tag');
  const read = await resolveProject(project, binding);
  assert.ok(await read.isAncestor(commit));
  for (const prior of [tag, 'HEAD', commit.slice(0, 40), 'f'.repeat(64), null]) {
    assert.equal(await read.isAncestor(prior), false);
  }
});

test('refuses missing scope, a directory outside Git and a repository without a commit', async t => {
  const { root, repo, project } = await fixture(t);
  const { binding } = await bindProject(project);
  await assert.rejects(resolveProject(join(repo, 'missing'), binding), /Project binding/);
  await assert.rejects(bindProject(root), /Project binding/);
  const empty = join(root, 'empty checkout');
  await mkdir(empty);
  await git(empty, 'init');
  await assert.rejects(bindProject(empty), /Project binding/);
});

test('a verified ancestor older than the recent walk still resumes', async t => {
  const { repo, project, first } = await fixture(t);
  const { binding } = await bindProject(project);
  const lines = [];
  for (let i = 0; i < 513; i++) {
    lines.push('commit refs/heads/continued', 'mark :' + (i + 1), 'committer Fixture <fixture@example.invalid> 1700000000 +0000',
      'data 1', 'x', 'from ' + (i ? ':' + i : first), '');
  }
  const child = spawnSync('git', ['-C', repo, 'fast-import', '--quiet'], {
    input: lines.join('\n') + '\n', encoding: 'utf8', timeout: 30000, windowsHide: true,
    env: { ...Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^git_/i.test(key))),
      GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null' },
  });
  assert.equal(child.status, 0, child.stderr);
  await git(repo, 'checkout', '-q', 'continued');
  const read = await resolveProject(project, binding);
  assert.equal(await read.isAncestor(first), true);
  assert.equal(await read.isAncestor(await git(repo, 'rev-parse', 'HEAD~7')), true);
});
