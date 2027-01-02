import assert from 'node:assert/strict';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { mkdtemp, readFile, readdir, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fixture } from '../bench/practicalHandoff.mjs';
import { enrollProject, openProject } from '../src/projectHost.js';
import { approveProposal, cancel, grantResume, pairClient, resumeForHost, stageProposal } from '../src/projectProposal.js';

const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
const integration = { skip: !bridge, timeout: 180000 };
const proposal = { kind: 'decision', source: 'ADR-7', text: 'Sort by release date.' };

async function setup(t) {
  const root = await mkdtemp(join(await realpath(tmpdir()), 'project-tools-'));
  t.after(() => rm(root, { recursive: true, force: true, maxRetries: 5 }));
  const { project } = await fixture(root, bridge);
  const options = { ...project, clientPath: join(root, 'client') };
  await enrollProject(options);
  const open = () => openProject(options);
  await pairClient(options, await open());
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) =>
    ['PATH','WINDIR','SYSTEMROOT','TMP','TEMP','TMPDIR'].includes(k.toUpperCase())));
  const run = (file, args, input) => spawnSync(process.execPath, [join(import.meta.dirname, '..', file), ...args], {
    input, encoding: 'utf8', cwd: options.directory, windowsHide: true, timeout: 60000,
    env: { ...env, PNEUMA_PROJECT_CLIENT: options.clientPath, PNEUMA_VERIFIED_BRIDGE: bridge,
      PNEUMA_PROJECT_HOME: options.stateDir, PNEUMA_PROJECT_CREDENTIAL: options.credentialPath },
  });
  function call(name, args = {}) {
    const input = [
      { method: 'initialize', id: 1, params: { protocolVersion: '2025-06-18', capabilities: {},
        clientInfo: { name: 'fixture', version: '1' } } },
      { method: 'notifications/initialized' },
      { method: 'tools/call', id: 2, params: { name, arguments: args } },
    ].map(row => JSON.stringify({ jsonrpc: '2.0', ...row })).join('\n') + '\n';
    const child = run('project-mcp.mjs', [], input);
    assert.equal(child.status, 0, child.stderr);
    return JSON.parse(child.stdout.trim().split('\n').at(-1)).result;
  }
  return { root, options, open, call, run };
}

test('stdio stages an encrypted proposal and releases only the reviewed selection once', integration, async t => {
  const { root, options, open, call, run } = await setup(t);
  const result = call('project_capture', proposal);
  const { proposalId } = JSON.parse(result.content[0].text);
  assert.match(proposalId, /^[0-9a-f]{32}$/);
  assert.ok(!JSON.stringify(result).includes(proposal.text));
  const pending = (await readdir(root)).find(name => name.endsWith('.proposal'));
  assert.ok(!(await readFile(join(root, pending))).includes(proposal.text));
  assert.equal(call('project_capture', proposal).isError, true);
  assert.equal(run('project.mjs', ['approve'], 'APPROVE ' + proposalId + '\n').status, 1);
  const first = await open();
  assert.equal(first.brief.decisions.length, 0);
  await assert.rejects(approveProposal(options, first, async () => false));
  await approveProposal(options, first, async row => row.proposalId === proposalId && row.text === proposal.text);
  await (await open()).change({ action: 'record', kind: 'work', text: 'Do not export this.', source: 'issue 8' });
  const current = await open();
  assert.equal(call('project_resume').isError, true);
  const ids = current.brief.decisions.map(d => d.recordId);
  let preview;
  await grantResume(options, current, ids, async body => { preview = body; return true; });
  const other = { ...options, clientPath: join(root, 'second') };
  await pairClient(other, current);
  await assert.rejects(resumeForHost(other, current));
  const excerpt = JSON.parse(call('project_resume').content[0].text);
  assert.deepEqual(excerpt, preview);
  assert.deepEqual(excerpt.rows.map(r => r.text), [proposal.text]);
  assert.equal(call('project_resume').isError, true);
});

test('cancellation, changed position and conflicts stop project release', integration, async t => {
  const { options, open } = await setup(t);
  await (await open()).change({ action: 'record', ...proposal });
  const before = await open();
  const ids = before.brief.decisions.map(d => d.recordId);
  await grantResume(options, before, ids, async () => true);
  await cancel(options, before, 'grant');
  await assert.rejects(resumeForHost(options, before));
  await grantResume(options, before, ids, async () => true);
  await stageProposal(options, before, proposal);
  await before.change({ action: 'record', kind: 'conflict', source: 'ADR-8', text: 'Sorting is disputed.' });
  const after = await open();
  await assert.rejects(resumeForHost(options, before));
  await assert.rejects(resumeForHost(options, after));
  await assert.rejects(approveProposal(options, after, async () => true));
  await cancel(options, after, 'grant');
  await cancel(options, after, 'proposal');
  await assert.rejects(grantResume(options, after, ids, async () => true));
});

test('expired approvals stay unusable and racing consumers cannot both read', integration, async t => {
  const { options, open } = await setup(t);
  await (await open()).change({ action: 'record', ...proposal });
  const current = await open();
  const ids = current.brief.decisions.map(d => d.recordId);
  await assert.rejects(pairClient({ ...options, clientPath: options.credentialPath + '.position.pending' }, current));
  await stageProposal(options, current, proposal);
  await grantResume(options, current, ids, async () => true);
  const future = Date.now() + 600001;
  const clock = t.mock.method(Date, 'now', () => future);
  await assert.rejects(approveProposal(options, current, async () => true));
  await assert.rejects(resumeForHost(options, current));
  clock.mock.restore();
  await cancel(options, current, 'proposal');
  await cancel(options, current, 'grant');
  await grantResume(options, current, ids, async () => true);
  const results = await Promise.allSettled([resumeForHost(options, current), resumeForHost(options, current)]);
  assert.equal(results.filter(row => row.status === 'fulfilled').length, 1);
});
