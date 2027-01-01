import { test } from 'node:test';
import assert from 'node:assert/strict';
import { cp, mkdir, mkdtemp, readFile, realpath, rm, writeFile, readdir } from 'node:fs/promises';
import { spawnSync, execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { compareProjects } from '../bench/projectComparison.mjs';
import { projectBrief } from '../src/projectResume.js';
import { enrollProject, openProject } from '../src/projectHost.js';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
const integration = { skip: !bridge, timeout: 180000 };
const cli = join(import.meta.dirname, '..', 'project.mjs');
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) =>
  ['PATH','WINDIR','SYSTEMROOT','TMP','TEMP','TMPDIR'].includes(k.toUpperCase())));

async function fixture(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'project-host-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const repo = join(root, 'repo');
  const directory = join(repo, 'exporter');
  const sibling = join(repo, 'editor');
  for (const path of [directory, sibling]) {
    await mkdir(path, { recursive: true });
    await writeFile(join(path, 'sample.txt'), 'Synthetic input\n');
  }
  const git = (...args) => execFileSync('git', args, { cwd: repo, windowsHide: true,
    env: { ...env, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_AUTHOR_NAME: 'Test', GIT_COMMITTER_NAME: 'Test',
      GIT_AUTHOR_EMAIL: 'test@example.invalid', GIT_COMMITTER_EMAIL: 'test@example.invalid' } });
  git('init', '-q', '--initial-branch=main');
  git('add', '.');
  git('commit', '-qm', 'Fixture');
  const stateDir = join(root, 'private');
  const credentialPath = join(root, 'separate.key');
  const options = { stateDir, credentialPath, directory, bridge };
  const run = (args, input = '', cwd = directory, ok = true, maxBytes = 8192) => {
    const result = spawnSync(process.execPath, [cli, ...args], { input, encoding: 'utf8', cwd, windowsHide: true,
      env: { ...env, PNEUMA_VERIFIED_BRIDGE: bridge, PNEUMA_PROJECT_HOME: stateDir,
        PNEUMA_PROJECT_CREDENTIAL: credentialPath, PNEUMA_PROJECT_WITNESS: join(root, 'position'),
        PNEUMA_PROJECT_BYTES: String(maxBytes) } });
    assert.equal(result.status, ok ? 0 : 1, result.stderr);
    if (!ok) {
      assert.equal(result.stdout, '');
      assert.doesNotMatch(result.stderr, /Apricot|Auburn|sha256:/);
    }
    return result.stdout;
  };
  return { root, repo, sibling, git, options, run };
}

test('local CLI resume counts reports visible rows and budget omissions only', integration, async t => {
  const { run } = await fixture(t);
  run(['init']);
  run(['record', 'decision'], 'ADR-8\nStore the sample grid by row.\n');
  run(['record', 'work'], 'Issue 31\nCheck the amber fixture.\n');
  run(['record', 'conflict'], 'Issue 32\nTwo diagrams show different axes.\n');

  const json = run(['resume', 'json']);
  const brief = JSON.parse(json);
  const lookup = term => JSON.parse(run(['find'], term + '\n'));
  assert.deepEqual(lookup('AMBER').matches, brief.open);
  assert.deepEqual(lookup('grid grid').matches, brief.decisions);
  assert.deepEqual(lookup('gri').matches, []);
  assert.deepEqual(lookup('amber').conflicts, brief.conflicts);
  assert.equal(brief.decisions[0].text, 'Store the sample grid by row.');
  assert.equal(brief.open[0].text, 'Check the amber fixture.');
  assert.equal(brief.conflicts[0].text, 'Two diagrams show different axes.');
  assert.match(run(['resume']), /## Unresolved conflicts/);
  assert.deepEqual(JSON.parse(run(['resume', 'counts'])), {
    decisions: 1, open: 1, conflicts: 1,
    omitted: { invalid: 0, duplicate: 0, stale: 0, budget: 0 },
  });

  const maxBytes = Buffer.byteLength(json.trimEnd(), 'utf8') - 1;
  assert.deepEqual(JSON.parse(run(['resume', 'counts'], '', undefined, true, maxBytes)), {
    decisions: 1, open: 1, conflicts: 0,
    omitted: { invalid: 0, duplicate: 0, stale: 0, budget: 1 },
  });
  assert.match(run(['--help']), /resume \[json\|counts\]/);
  run(['resume', 'unknown'], '', undefined, false);
  run(['resume', ''], '', undefined, false);
  run(['resume', 'counts', 'extra'], '', undefined, false);
});

test('local CLI resumes across worktrees, hides stale branches and rejects a sibling project', integration, async t => {
  const { root, git, run, sibling, options } = await fixture(t);
  run(['init']);
  run(['record', 'decision'], 'ADR-3\nUse Apricot for the sample.\n');
  run(['record', 'commitment'], 'Issue 18\nBring the sample.\n');
  const first = JSON.parse(run(['resume', 'json']));
  assert.equal(first.open.length, 1);
  const second = join(root, 'second');
  git('worktree', 'add', '-q', '-b', 'alternate', second);
  const linked = join(second, 'exporter');
  assert.deepEqual(JSON.parse(run(['resume', 'json'], '', linked)), first);
  run(['resume'], '', sibling, false);
  git('commit', '-qm', 'Change on main', '--allow-empty');
  run(['correct'], first.decisions[0].recordId + '\nADR-4\nUse Auburn instead.\n');
  const alternate = JSON.parse(run(['resume', 'json'], '', linked));
  assert.equal(alternate.omitted.stale, 1);
  assert.equal(alternate.decisions.length, 0);
  assert.doesNotMatch(JSON.stringify(alternate), /Apricot|Auburn/);
  const corrected = JSON.parse(run(['resume', 'json']));
  assert.equal(corrected.decisions[0].previous, first.decisions[0].recordId);
  run(['withdraw'], first.decisions[0].recordId + '\n', options.directory, false);
  run(['complete'], first.open[0].recordId + '\n');
  const md = run(['resume']);
  assert.match(md, /Auburn/);
  assert.doesNotMatch(md, /Apricot|Bring the sample/);
  run(['withdraw'], corrected.decisions[0].recordId + '\n');
  assert.equal(JSON.parse(run(['resume', 'json'])).decisions.length, 0);
});

test('position and credential guard writes, read-only replay and witnessed erasure', integration, async t => {
  const { options, root } = await fixture(t);
  const { stateDir, credentialPath } = options;
  await assert.rejects(enrollProject({ ...options, stateDir: join(options.directory, 'unsafe') }));
  await enrollProject(options);
  await assert.rejects(enrollProject(options));
  const original = await openProject(options);
  const record = { action:'record', kind:'decision', source:'Issue 19', text:'ApricotCanary742' };
  await original.change(record);
  await assert.rejects(original.change(record));
  const after = await openProject(options);
  const [item] = after.brief.decisions;
  assert.ok(item.recordId && item.sourceId);
  const wrong = spawnSync(bridge, ['--project-stdio', '--vault', join(stateDir, 'vault'), '--keys', join(stateDir, 'keys')],
    { input: JSON.stringify({ session: '9'.repeat(64), command: { action: 'read' } }), encoding: 'utf8', env, windowsHide:true });
  assert.equal(wrong.status, 1);
  assert.equal(wrong.stdout, '');
  assert.doesNotMatch(wrong.stderr, /Apricot|sha256:/);
  let moderated = 0;
  await assert.rejects(after.infer({ grant: { ...after.authority }, task:'summarise',
    checkGrant: async () => { moderated++; return false; } }));
  assert.equal(moderated, 1);
  const witness = join(root, 'witness');
  await after.saveWitness(witness);
  await assert.rejects(after.saveWitness(witness));
  const recovered = await openProject(options, { witness });
  assert.deepEqual(recovered.brief, after.brief);
  await after.guard();
  const backup = join(root, 'backup');
  await cp(stateDir, backup, { recursive:true });
  await assert.rejects(after.infer({
    task: 'summarise', grant: { ...after.authority },
    checkGrant: async () => {
      await after.erase(item.id);
      return true;
    },
  }), /Project unavailable or changed/);
  await assert.rejects(openProject(options, { witness }));
  const latest = await openProject(options);
  assert.equal(latest.brief.decisions.length, 0);
  const now = join(root, 'erased');
  await latest.saveWitness(now);
  await assert.rejects(openProject({ ...options, stateDir:backup }, { witness: now }));
  await assert.rejects(openProject({ ...options, stateDir:backup }));
  await assert.rejects(openProject({ ...options, stateDir:backup }, { witness }));
  assert.deepEqual((await openProject(options, { witness: now })).brief, latest.brief);
  await assert.rejects(after.guard());
  await assert.rejects(after.saveWitness(join(root, 'stale')));
  for (const path of await readdir(stateDir, { recursive:true, withFileTypes:true })) {
    if (path.isFile()) assert.equal((await readFile(join(path.parentPath, path.name))).includes(record.text), false);
  }
  await writeFile(credentialPath, 'invalid');
  await assert.rejects(latest.change(record));
  await assert.rejects(openProject(options));
});

test('independently authored project controls retain exact current sources and all required holds', async () => {
  const { cases } = await compareProjects(items => projectBrief(items, {
    commit: '9'.repeat(40), staleIds: [], maxBytes: 8192,
  }));
  assert.ok(cases.length >= 2);
  for (const { projectBrief: result, currentMarkdown: control } of cases) {
    assert.equal(result.status, 'ok');
    assert.equal(result.counts.mistakes + result.counts.omissions + result.counts.unexpectedRows, 0);
    assert.equal(result.counts.supersededPresent, 0);
    assert.equal(result.counts.exactProvenance, result.counts.correctContent);
    assert.ok(result.counts.unresolvedRefusals && result.counts.appropriateSilence);
    assert.deepEqual(result.counts, control.counts);
  }
});
