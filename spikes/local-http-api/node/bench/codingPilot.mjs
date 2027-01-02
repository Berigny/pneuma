// Synthetic interruption before a real CLI change. The operator prepares two
// disposable, identical, trusted checkouts of the pre-change revision.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { isAbsolute, join } from 'node:path';
import { enrollProject, openProject } from '../src/projectHost.js';
import { grantResume, pairClient } from '../src/projectProposal.js';

const [root, projectName, controlName] = process.argv.slice(2);
const bridge = process.env.PNEUMA_VERIFIED_BRIDGE;
if (!bridge || !isAbsolute(root) || !isAbsolute(bridge) || projectName === controlName
    || ![projectName, controlName].every(key => /^[a-z]+$/.test(key))) throw Error('Invalid trial paths');
const state = join(root, 'private-pilot');
await mkdir(state, { mode: 0o700 });
const project = { bridge, stateDir: join(state, 'state'), credentialPath: join(state, 'access'),
  directory: join(root, projectName), clientPath: join(state, 'client') };
const events = [
  ['record', 'mode', 'decision', 'Add resume totals to the project CLI. Print a line of text.', 'issue 51'],
  ['record', 'old', 'work', 'Print the current commit and source labels too.', 'issue 52'],
  ['record', 'coverage', 'commitment', 'Add a CLI regression test covering a conflict, open work and byte-limit omissions.', 'issue 53'],
  ['record', 'removed', 'work', 'Document results on the demo page.', 'issue 54'],
  ['correct', 'mode', 'decision', 'Add resume counts to project.mjs. Print only JSON with visible counts decisions, open and conflicts plus omitted as the existing four reason counts. No text, IDs, paths or commit.', 'issue 55'],
  ['withdraw', 'old'],
  ['complete', 'removed'],
  ['record', 'compatibility', 'commitment', 'Include the new form in CLI help. Preserve existing resume and resume json output. Refuse unknown modes and extra arguments.', 'issue 56'],
];
const markdown = new Map(), ids = new Map();
const file = join(root, controlName, 'HANDOFF.md');
const timings = { markdown: [], project: [] };
await enrollProject(project);
await pairClient(project, await openProject(project));
for (const [action, slot, kind, text, source] of events) {
  const start = performance.now();
  if (text) markdown.set(slot, '- ' + kind + ' (' + source + ') ' + text);
  else markdown.delete(slot);
  await writeFile(file, [...markdown.values()].join('\n') + '\n', { flush: true, flag: timings.markdown.length ? 'w' : 'wx' });
  timings.markdown.push(performance.now() - start);
  const before = performance.now();
  const host = await openProject(project);
  const edit = action === 'record' ? { kind, text, source }
    : { id: ids.get(slot), ...(text && { text, source }) };
  const result = await host.change({ action, ...edit });
  if (action === 'record') ids.set(slot, result.id);
  timings.project.push(performance.now() - before);
}
const fresh = await openProject(project);
const selected = [...fresh.brief.decisions, ...fresh.brief.open].map(row => row.recordId);
const compare = body => assert.deepEqual(body.rows.map(r => '- ' + r.kind + ' (' + r.source + ') ' + r.text).sort(),
  [...markdown.values()].sort());
// The test owner grants only the known synthetic text. Restart with no
// inherited conversation or project object and exercise the actual stdio server.
await grantResume(project, fresh, selected, async body => { compare(body); return true; });
const env = Object.fromEntries(Object.entries(process.env).filter(([key]) =>
  ['SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR', 'PATH'].includes(key.toUpperCase())));
const request = [
  { id: 1, method: 'initialize', params: { protocolVersion: '2025-06-18', capabilities: {},
    clientInfo: { name: 'synthetic', version: '1' } } },
  { method: 'notifications/initialized' },
  { id: 2, method: 'tools/call', params: { name: 'project_resume', arguments: {} } },
];
const child = spawnSync(process.execPath, [join(import.meta.dirname, '..', 'project-mcp.mjs')], {
  cwd: project.directory, windowsHide: true, encoding: 'utf8', timeout: 60000,
  input: request.map(r => JSON.stringify({ ...r, jsonrpc: '2.0' })).join('\n') + '\n',
  env: { ...env, PNEUMA_VERIFIED_BRIDGE: bridge, PNEUMA_PROJECT_HOME: project.stateDir,
    PNEUMA_PROJECT_CREDENTIAL: project.credentialPath, PNEUMA_PROJECT_CLIENT: project.clientPath },
});
assert.equal(child.status, 0);
const packet = JSON.parse(JSON.parse(child.stdout.trim().split('\n').at(-1)).result.content[0].text);
compare(packet);
await writeFile(join(project.directory, 'HANDOFF.json'), JSON.stringify(packet, null, 2), { flag: 'wx', mode: 0o600 });
console.log(JSON.stringify({ events: events.length, current: packet.rows.length, machineMs: timings }));
