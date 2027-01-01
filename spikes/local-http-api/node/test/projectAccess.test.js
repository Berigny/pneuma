import assert from 'node:assert/strict';
import { createHmac, randomBytes } from 'node:crypto';
import { chmod, copyFile, link, mkdir, mkdtemp, readFile, realpath, rename, rm, stat, symlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { enrollHost, unlockHost } from '../src/projectAccess.js';

const WINDOWS = process.platform === 'win32';
const REFUSAL = { message: 'Project host access refused.' };
const binding = { scope: 'synthetic-project', repository: { marker: 'scripted', roots: ['one', 'two'] } };

async function fixture(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'project-access-test-'));
  t.after(() => rm(root, { recursive: true, force: true }));
  const state = join(root, 'state');
  return { root, state, credential: join(root, 'held-key'), metadata: join(state, 'project-host.json') };
}

test('enrolls once and reopens an opaque session with a detached, immutable binding', async t => {
  const { state, credential } = await fixture(t);
  const input = structuredClone(binding);
  const first = await enrollHost(state, credential, input);
  input.repository.roots[0] = 'changed';
  const reopened = await unlockHost(state, credential);
  assert.deepEqual(first.binding, binding);
  assert.deepEqual(reopened.binding, binding);
  assert.match(first.sessionId, /^[0-9a-f]{64}$/);
  assert.equal(reopened.sessionId, first.sessionId);
  assert.throws(() => reopened.binding.repository.roots.push('other'), TypeError);
  assert.throws(() => { reopened.sessionId = 'other'; }, TypeError);
  await mkdir(join(state, 'vault'), { mode: 0o700 });
  await first.check();
  await reopened.check();
  const [rawKey, proof] = (await readFile(credential, 'utf8')).trim().split(':');
  assert.notEqual(first.sessionId, proof);
  const recorded = await readFile(join(state, 'project-host.json'), 'utf8');
  assert.equal(recorded.includes(rawKey), false);
  assert.equal(recorded.includes(first.sessionId), false);
  assert.equal(Object.hasOwn(JSON.parse(recorded), 'sessionId'), false);
  assert.match(JSON.parse(recorded).nonce, /^[0-9a-f]{64}$/);
});

test('each enrollment is isolated and a credential for another state cannot unlock it', async t => {
  const { root, state, credential } = await fixture(t);
  const otherState = join(root, 'other-state');
  const otherCredential = join(root, 'other-key');
  const first = await enrollHost(state, credential, binding);
  const second = await enrollHost(otherState, otherCredential, binding);
  assert.notEqual(first.sessionId, second.sessionId);
  await assert.rejects(unlockHost(state, otherCredential), REFUSAL);
  await assert.rejects(unlockHost(otherState, credential), REFUSAL);
  await first.check();
  await second.check();
});

for (const field of ['binding', 'nonce']) {
  test('refuses changed ' + field + ' during unlock and during an existing check', async t => {
    const { state, credential, metadata } = await fixture(t);
    const access = await enrollHost(state, credential, binding);
    const stateData = JSON.parse(await readFile(metadata, 'utf8'));
    stateData[field] = field === 'binding' ? { scope: 'unrelated' } : 'a'.repeat(64);
    await writeFile(metadata, JSON.stringify(stateData));
    await assert.rejects(access.check(), REFUSAL);
    await assert.rejects(unlockHost(state, credential), REFUSAL);
  });
}

test('refuses absent and changed credentials with path-free failures', async t => {
  const { root, state, credential } = await fixture(t);
  const access = await enrollHost(state, credential, binding);
  const backup = join(root, 'held-aside');
  await rename(credential, backup);
  await assert.rejects(access.check(), REFUSAL);
  await assert.rejects(unlockHost(state, credential), REFUSAL);
  const original = await readFile(backup, 'utf8');
  await writeFile(credential, (original[0] === '0' ? '1' : '0') + original.slice(1), { mode: 0o600 });
  await assert.rejects(access.check(), REFUSAL);
  await assert.rejects(unlockHost(state, credential), REFUSAL);
});

test('restoration requires an explicit unlock after a failed check', async t => {
  const { root, state, credential } = await fixture(t);
  const access = await enrollHost(state, credential, binding);
  const aside = join(root, 'held-aside');
  await rename(credential, aside);
  await assert.rejects(access.check(), REFUSAL);
  await rename(aside, credential);
  await assert.rejects(access.check(), REFUSAL);
  assert.equal((await unlockHost(state, credential)).sessionId, access.sessionId);
});

test('refuses an independently replaced credential even with a correct proof of the state', async t => {
  const { state, credential, metadata } = await fixture(t);
  const access = await enrollHost(state, credential, binding);
  const key = randomBytes(32);
  const proof = createHmac('sha256', key).update('project-host/1\0').update(await readFile(metadata)).digest('hex');
  await writeFile(credential, key.toString('hex') + ':' + proof + '\n');
  await assert.rejects(access.check(), REFUSAL);
  await assert.rejects(unlockHost(state, credential), REFUSAL);
});

test('refuses replacing a file for an open handle even when its bytes match', async t => {
  const { root, state, credential } = await fixture(t);
  const access = await enrollHost(state, credential, binding);
  const moved = join(root, 'moved-key');
  await rename(credential, moved);
  await copyFile(moved, credential);
  await assert.rejects(access.check(), REFUSAL);
  assert.equal((await unlockHost(state, credential)).sessionId, access.sessionId);
});

test('refuses existing targets, overlap, relative paths and invalid binding', async t => {
  const { root, state, credential } = await fixture(t);
  await assert.rejects(enrollHost('relative-state', credential, binding), REFUSAL);
  await assert.rejects(enrollHost(state, join(state, 'nested-key'), binding), REFUSAL);
  await assert.rejects(enrollHost(state, credential, { missing: undefined }), REFUSAL);
  await assert.rejects(enrollHost(state, credential, []), REFUSAL);
  await writeFile(credential, 'keep this', { mode: 0o600 });
  await assert.rejects(enrollHost(state, credential, binding), REFUSAL);
  assert.equal(await readFile(credential, 'utf8'), 'keep this');
  await mkdir(state, { mode: 0o700 });
  await assert.rejects(enrollHost(state, join(root, 'new-key'), binding), REFUSAL);
  await assert.rejects(unlockHost(state, credential), REFUSAL);
});

test('refuses linked directories and hard linked credentials', async t => {
  const { root, state, credential } = await fixture(t);
  const access = await enrollHost(state, credential, binding);
  const alternate = join(root, 'alias');
  await symlink(state, alternate, WINDOWS ? 'junction' : 'dir');
  await assert.rejects(unlockHost(alternate, credential), REFUSAL);
  await assert.rejects(enrollHost(join(alternate, 'elsewhere'), join(root, 'new-key'), binding), REFUSAL);
  const hard = join(root, 'hard-key');
  await link(credential, hard);
  await assert.rejects(unlockHost(state, hard), REFUSAL);
  await assert.rejects(unlockHost(state, credential), REFUSAL);
  await assert.rejects(access.check(), REFUSAL);
});

test('refuses a symbolic credential and preserves an existing link',
  { skip: WINDOWS && 'Windows file symlinks require an optional host privilege' }, async t => {
    const { root, state, credential } = await fixture(t);
    const access = await enrollHost(state, credential, binding);
    const alternate = join(root, 'alias-key');
    await symlink(credential, alternate, 'file');
    await assert.rejects(unlockHost(state, alternate), REFUSAL);
    await assert.rejects(enrollHost(join(root, 'new-state'), alternate, binding), REFUSAL);
    assert.equal((await readFile(alternate, 'utf8')), (await readFile(credential, 'utf8')));
    await access.check();
  });

test('creation sets owner-only modes and check refuses broadened permissions',
  { skip: WINDOWS && 'POSIX mode assertions do not apply to Windows ACLs' }, async t => {
    const { state, credential, metadata } = await fixture(t);
    const access = await enrollHost(state, credential, binding);
    assert.equal((await stat(state)).mode & 0o777, 0o700);
    assert.equal((await stat(metadata)).mode & 0o777, 0o600);
    assert.equal((await stat(credential)).mode & 0o777, 0o600);
    for (const [path, wider, privateMode] of [[state, 0o755, 0o700], [credential, 0o644, 0o600], [metadata, 0o644, 0o600]]) {
      await chmod(path, wider);
      await assert.rejects(access.check(), REFUSAL);
      await assert.rejects(unlockHost(state, credential), REFUSAL);
      await chmod(path, privateMode);
    }
  });

test('concurrent enrollments for one credential cannot both become live', async t => {
  const { root, state, credential } = await fixture(t);
  const other = join(root, 'second-state');
  const results = await Promise.allSettled([state, other].map(path => enrollHost(path, credential, binding)));
  assert.equal(results.filter(result => result.status === 'fulfilled').length, 1);
  const winner = results[0].status === 'fulfilled' ? 0 : 1;
  const paths = [state, other];
  await unlockHost(paths[winner], credential);
  await assert.rejects(unlockHost(paths[1 - winner], credential), REFUSAL);
});
