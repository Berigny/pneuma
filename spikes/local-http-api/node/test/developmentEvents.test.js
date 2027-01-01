import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, readdir, realpath, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fixture } from '../bench/practicalHandoff.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';
import { observeDevelopment } from '../src/developmentEvents.js';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
test('development observations bind exact committed sources, survive restarts and never create decisions',
  { skip: !bridge, timeout: 90000 }, async t => {
    const root = await mkdtemp(join(await realpath(tmpdir()), 'development-'));
    t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
    const { project: opts } = await fixture(root, bridge);
    const git = (...args) => execFileSync('git', ['-c', 'core.autocrlf=false', ...args], {
      cwd: opts.directory, windowsHide: true,
      env: { ...Object.fromEntries(Object.entries(process.env).filter(([k]) => !/^git_/i.test(k))),
        GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_AUTHOR_NAME: 'Fixture',
        GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_NAME: 'Fixture',
        GIT_COMMITTER_EMAIL: 'fixture@example.invalid' },
    });
    const base = join(opts.directory, 'spikes/local-http-api/node');
    for (const file of ['package.json', 'src/projectCapture.js', 'src/projectResume.js',
      'test/projectCapture.test.js', 'test/projectResume.test.js']) {
      await mkdir(dirname(join(base, file)), { recursive: true });
      await writeFile(join(base, file), await readFile(join(import.meta.dirname, '..', file)));
    }
    git('add', '.');
    git('commit', '-qm', 'Synthetic project files');
    await enrollProject(opts);
    const start = await openProject(opts);
    const first = await observeDevelopment(opts, start);
    assert.equal(first.outcome, 'passed');
    assert.ok(first.total > 0 && first.passed === first.total);
    const current = await openProject(opts);
    assert.equal(current.position, start.position);
    assert.deepEqual(current.brief.decisions, []);
    const cached = await observeDevelopment(opts, current);
    assert.equal(cached.cached, true);
    assert.equal(cached.id, first.id);

    const changed = join(base, 'test/projectResume.test.js');
    await writeFile(changed, "throw Error('synthetic untrusted edit');\n");
    const clean = await observeDevelopment(opts, current, { rerun: true });
    assert.equal(clean.outcome, 'passed');
    assert.notEqual(clean.id, first.id);
    git('add', '.');
    git('commit', '-qm', 'Synthetic changed test');
    await assert.rejects(observeDevelopment(opts, current));
    const after = await openProject(opts);
    const mismatch = await observeDevelopment(opts, after);
    assert.equal(mismatch.outcome, 'unmatched');
    assert.equal(mismatch.total, 0);
    const receipts = (await readdir(opts.stateDir)).filter(name => name.startsWith('development-'));
    assert.equal(receipts.length, 3);
    const file = join(opts.stateDir, receipts.find(name => name.endsWith(mismatch.id)));
    const raw = await readFile(file, 'utf8');
    assert.doesNotMatch(raw, /synthetic untrusted edit|Synthetic changed test/);
    await writeFile(file, raw.replace('unmatched', 'passed'));
    await assert.rejects(observeDevelopment(opts, after));
  });
