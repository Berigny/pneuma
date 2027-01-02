// Measure fresh CLI processes on the same six writes, with and without
// intervening Git revisions. No worker, private repository or human input.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fixture } from './practicalHandoff.mjs';

const bridge = await realpath(process.env.PNEUMA_VERIFIED_BRIDGE);
const cli = join(import.meta.dirname, '..', 'project.mjs');
const parent = await realpath(tmpdir());
const clean = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
  ['SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR', 'PATH'].includes(key.toUpperCase())));

async function measure(advance) {
  const root = await mkdtemp(join(parent, 'project-latency-'));
  try {
    const { project } = await fixture(root, bridge);
    const env = { ...clean, PNEUMA_VERIFIED_BRIDGE: bridge, PNEUMA_PROJECT_HOME: project.stateDir,
      PNEUMA_PROJECT_CREDENTIAL: project.credentialPath };
    const run = (args, input = '') => {
      const started = performance.now();
      const child = spawnSync(process.execPath, [cli, ...args], { cwd: project.directory, input, env,
        timeout: 60000, windowsHide: true, encoding: 'utf8' });
      const ms = performance.now() - started;
      assert.equal(child.status, 0, 'Synthetic CLI command failed');
      return { ms, data: child.stdout && args[0] !== 'init' ? JSON.parse(child.stdout) : null };
    };
    run(['init']);
    const capture = [], resume = [], expected = [];
    for (let n = 1; n <= 6; n++) {
      const text = 'Check case ' + n + '.';
      expected.push(text);
      capture.push(run(['record', 'work'], 'issue ' + n + '\n' + text + '\n').ms);
      if (advance) {
        const child = spawnSync('git', ['commit', '--allow-empty', '-qm', 'Synthetic revision'], {
          cwd: project.directory, timeout: 15000, windowsHide: true,
          env: { ...clean, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_AUTHOR_NAME: 'Fixture', GIT_COMMITTER_NAME: 'Fixture',
            GIT_AUTHOR_EMAIL: 'fixture@example.invalid', GIT_COMMITTER_EMAIL: 'fixture@example.invalid' },
        });
        assert.equal(child.status, 0);
      }
    }
    for (let i = 0; i < 5; i++) {
      const { ms, data } = run(['resume', 'json']);
      assert.deepEqual(data.open.map(item => item.text).sort(), expected);
      assert.ok(Object.values(data.omitted).every(n => n === 0));
      resume.push(ms);
    }
    return { capture, resume };
  } finally {
    await rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}

console.log(JSON.stringify({ version: 'project-latency/1', unit: 'ms',
  same: await measure(false), advancing: await measure(true) }));
