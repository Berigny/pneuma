import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { cp, mkdir, mkdtemp, realpath, rm, symlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { promisify } from 'node:util';

import { linkedChange } from '../src/linkedChanges.js';

const exec = promisify(execFile);

async function git(repo, ...args) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^git_/iu.test(key)));
  const { stdout } = await exec('git', ['-C', repo, ...args], {
    env: { ...env, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_ALLOW_PROTOCOL: '',
      GIT_AUTHOR_NAME: 'Fixture Writer', GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
      GIT_COMMITTER_NAME: 'Fixture Writer', GIT_COMMITTER_EMAIL: 'fixture@example.invalid' },
    windowsHide: true,
  });
  return stdout.trim();
}

async function commit(repo, title) {
  await git(repo, 'add', '--', '.');
  await git(repo, 'commit', '-m', title);
  return git(repo, 'rev-parse', 'HEAD');
}

async function setup(t, hash = 'sha1') {
  const parent = await realpath(tmpdir());
  const repo = await mkdtemp(join(parent, 'linked-changes-'));
  t.after(async () => {
    const target = await realpath(repo);
    assert.equal(dirname(target), parent);
    assert.equal(target.toLowerCase(), repo.toLowerCase());
    await rm(target, { recursive: true, maxRetries: 5 });
  });
  await git(repo, 'init', '--initial-branch=main', '--object-format=' + hash);
  await git(repo, 'config', 'core.autocrlf', 'false');
  const folder = join(repo, 'scope');
  const sibling = join(repo, 'other');
  await mkdir(folder);
  await mkdir(sibling);
  const file = join(folder, 'note.txt');
  await writeFile(file, 'First fixture\n');
  await writeFile(join(sibling, 'note.txt'), 'Sibling fixture\n');
  return { repo, folder, sibling, file, first: await commit(repo, 'First fixture') };
}

function check(result, kind, dirty = false) {
  assert.deepEqual(Object.keys(result), ['kind', 'dirty', 'digest']);
  assert.equal(result.kind, kind);
  assert.equal(result.dirty, dirty);
  assert.match(result.digest, /^[a-f0-9]{64}$/u);
}

test('scoped clean, changed, restored and removed observations use tracked identities', async t => {
  const { repo, folder, sibling, file, first } = await setup(t);
  const see = tip => linkedChange(folder, first, tip, 'note.txt');
  const initial = await see(first);
  check(initial, 'unchanged');

  await writeFile(join(sibling, 'note.txt'), 'A different sibling\n');
  assert.deepEqual(await see(first), initial);
  const siblingTip = await commit(repo, 'Sibling changed');
  check(await see(siblingTip), 'unchanged');

  await writeFile(file, 'New linked fixture\n');
  const changed = await commit(repo, 'Changed linked file');
  check(await see(changed), 'changed');
  await writeFile(file, 'First fixture\n');
  const restored = await commit(repo, 'Restored linked file');
  check(await see(restored), 'restored');

  await git(repo, 'mv', 'scope/note.txt', 'scope/new-name.txt');
  await git(repo, 'commit', '-m', 'Move without linking the destination');
  check(await see(await git(repo, 'rev-parse', 'HEAD')), 'moved');
  // Keep the enrolled directory present when the last linked file disappears.
  await writeFile(join(folder, 'keep.txt'), 'Unrelated fixture\n');
  await git(repo, 'add', 'scope/keep.txt');
  await git(repo, 'rm', 'scope/new-name.txt');
  await git(repo, 'commit', '-m', 'Remove the moved input');
  check(await see(await git(repo, 'rev-parse', 'HEAD')), 'removed');
});

test('a reachable side branch with different linked bytes counts even when the merge keeps the tip bytes', async t => {
  const { repo, folder, file, first } = await setup(t);
  await git(repo, 'switch', '-c', 'side');
  await writeFile(file, 'Side fixture\n');
  await commit(repo, 'Side changed linked file');
  await git(repo, 'switch', 'main');
  await git(repo, 'merge', '-s', 'ours', '--no-edit', 'side');
  const tip = await git(repo, 'rev-parse', 'HEAD');
  check(await linkedChange(folder, first, tip, 'note.txt'), 'restored');
});

test('worktree and staging fingerprints bind changing bytes without trusting index ignore flags', async t => {
  const { repo, folder, file, first } = await setup(t);
  const see = () => linkedChange(folder, first, first, 'note.txt');
  const original = await see();
  await git(repo, 'update-index', '--assume-unchanged', 'scope/note.txt');
  await writeFile(file, 'Fixture worktree A\n');
  const one = await see();
  check(one, 'unchanged', true);
  assert.deepEqual(await see(), one);
  await writeFile(file, 'Fixture worktree B\n');
  const two = await see();
  check(two, 'unchanged', true);
  assert.notEqual(one.digest, two.digest);

  await git(repo, 'update-index', '--no-assume-unchanged', 'scope/note.txt');
  await git(repo, 'add', '--', 'scope/note.txt');
  await writeFile(file, 'First fixture\n');
  const staged = await see();
  check(staged, 'unchanged', true);
  assert.notEqual(staged.digest, two.digest);

  await git(repo, 'reset', 'HEAD', '--', 'scope/note.txt');
  const clean = await see();
  check(clean, 'unchanged');
  assert.notEqual(clean.digest, original.digest);
});

test('uses SHA-256 Git objects and detects a committed mode-only change', async t => {
  const { repo, folder, first } = await setup(t, 'sha256');
  assert.equal(first.length, 64);
  await git(repo, 'update-index', '--chmod=+x', 'scope/note.txt');
  await git(repo, 'commit', '-m', 'Mode changed');
  const changed = await git(repo, 'rev-parse', 'HEAD');
  const result = await linkedChange(folder, first, changed, 'note.txt');
  check(result, 'changed', process.platform !== 'win32');
});

test('diverged and uncertain histories stay distinct', async t => {
  const { repo, folder, file, first } = await setup(t);
  await git(repo, 'switch', '-c', 'other');
  await writeFile(file, 'Independent branch fixture\n');
  const other = await commit(repo, 'Independent edit');
  await git(repo, 'switch', 'main');
  await git(repo, 'commit', '--allow-empty', '-m', 'Advance first branch');
  const tip = await git(repo, 'rev-parse', 'HEAD');
  check(await linkedChange(folder, other, tip, 'note.txt'), 'diverged');
  check(await linkedChange(folder, first, other, 'note.txt'), 'unknown');
  check(await linkedChange(folder, 'f'.repeat(40), tip, 'note.txt'), 'unknown');
  await writeFile(file, 'Dirty at the unavailable source\n');
  const missing = 'f'.repeat(40);
  const dirty = await linkedChange(folder, missing, tip, 'note.txt');
  check(dirty, 'unknown', true);
  await writeFile(file, 'A second working edit\n');
  const edited = await linkedChange(folder, missing, tip, 'note.txt');
  check(edited, 'unknown', true);
  assert.notEqual(dirty.digest, edited.digest);
  await writeFile(join(repo, '.git', 'shallow'), tip + '\n');
  check(await linkedChange(folder, first, tip, 'note.txt'), 'unknown');
});

test('refuses unsafe paths, untracked sources and a link in the working path', async t => {
  const { folder, sibling, first } = await setup(t);
  for (const path of ['', '../other/note.txt', '/note.txt', 'C:/note.txt', 'note.txt:stream',
    'nested\\note.txt', '.git/HEAD', '*/note.txt', 'note.txt\n', 'missing.txt', 'aux.txt', 'K.txt']) {
    check(await linkedChange(folder, first, first, path), 'unknown');
  }
  await symlink(sibling, join(folder, 'redirect'), process.platform === 'win32' ? 'junction' : 'dir');
  check(await linkedChange(folder, first, first, 'redirect/note.txt'), 'unknown', true);
});

test('unmerged index entries are ambiguous and include the current working bytes', async t => {
  const { repo, folder, file, first } = await setup(t);
  await git(repo, 'switch', '-c', 'side');
  await writeFile(file, 'Side fixture\n');
  await commit(repo, 'Side edit');
  await git(repo, 'switch', 'main');
  await writeFile(file, 'Main fixture\n');
  const tip = await commit(repo, 'Main edit');
  await assert.rejects(git(repo, 'merge', '--no-edit', 'side'), error => error.code === 1);
  const see = () => linkedChange(folder, first, tip, 'note.txt');
  const conflict = await see();
  check(conflict, 'ambiguous', true);
  await writeFile(file, 'Unstaged resolution\n');
  const resolved = await see();
  check(resolved, 'ambiguous', true);
  assert.notEqual(resolved.digest, conflict.digest);
});

test('configured filters and diff commands never run during observation', async t => {
  const { repo, folder, file, first } = await setup(t);
  await writeFile(join(repo, '.gitattributes'), '*.txt filter=fixture diff=fixture\n');
  await git(repo, 'add', '--', '.gitattributes');
  await git(repo, 'commit', '-m', 'Add synthetic attributes');
  const tip = await git(repo, 'rev-parse', 'HEAD');
  const command = 'echo was-run > fixture-command-ran';
  await git(repo, 'config', 'filter.fixture.clean', command);
  await git(repo, 'config', 'filter.fixture.smudge', command);
  await git(repo, 'config', 'filter.fixture.required', 'true');
  await git(repo, 'config', 'diff.fixture.command', command);
  await git(repo, 'config', 'diff.external', command);
  await git(repo, 'config', 'core.fsmonitor', command);
  await writeFile(file, 'A working edit through no filter\n');
  const result = await linkedChange(folder, first, tip, 'note.txt');
  check(result, 'unchanged', true);
  await git(repo, 'config', 'core.fsmonitor', 'false');
  assert.equal(await git(repo, 'ls-files', '--others', '--exclude-standard'), '');
});

test('linked checkouts use their own stage and reject a copied registration', async t => {
  const { repo, folder, file, first } = await setup(t);
  const linked = join(repo, 'linked-checkout');
  await git(repo, 'worktree', 'add', '-b', 'linked', linked, first);
  const scope = join(linked, 'scope');
  const clean = await linkedChange(scope, first, first, 'note.txt');
  check(clean, 'unchanged');
  await writeFile(join(scope, 'note.txt'), 'Linked worktree fixture\n');
  await git(linked, 'add', '--', 'scope/note.txt');
  check(await linkedChange(scope, first, first, 'note.txt'), 'unchanged', true);
  check(await linkedChange(folder, first, first, 'note.txt'), 'unchanged');

  const copy = join(repo, 'copied-checkout');
  await cp(linked, copy, { recursive: true });
  check(await linkedChange(join(copy, 'scope'), first, first, 'note.txt'), 'unknown');
});

test('the committed source must be a regular blob', async t => {
  const { repo, folder, file, first } = await setup(t);
  const oid = await git(repo, 'rev-parse', 'HEAD:scope/note.txt');
  await git(repo, 'update-index', '--cacheinfo', '120000,' + oid + ',scope/note.txt');
  await git(repo, 'commit', '-m', 'Record a linked path without following it');
  const linked = await git(repo, 'rev-parse', 'HEAD');
  check(await linkedChange(folder, first, linked, 'note.txt'), 'unknown');
});
