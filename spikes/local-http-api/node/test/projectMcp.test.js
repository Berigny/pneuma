import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Readable, Writable } from 'node:stream';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { createProjectMcp, serveProjectMcp } from '../src/projectMcp.js';

const options = Object.freeze({
  directory: 'fixture-project', bridge: 'fixture-bridge',
  stateDir: 'fixture-state', credentialPath: 'fixture-access',
});
const commit = 'a'.repeat(40);
const input = { kind: 'decision', source: 'ADR-7', text: 'Use a tab separator.' };
const request = (id, method, params) => ({
  jsonrpc: '2.0', id, method, ...(params === undefined ? {} : { params }),
});
const initialize = (version = '2025-06-18') => request(1, 'initialize', {
  protocolVersion: version, capabilities: {}, clientInfo: { name: 'fixture', version: '1' },
});
const initialized = { jsonrpc: '2.0', method: 'notifications/initialized' };
const call = (id, name, args) => request(id, 'tools/call', {
  name, ...(args === undefined ? {} : { arguments: args }),
});
const toolValue = message => JSON.parse(message.result.content[0].text);

function fixture(overrides = {}) {
  const events = [];
  const project = {
    brief: { commit, conflicts: [{ text: 'Private fixture conflict.' }] },
    change() { throw new Error('Unexpected publication'); },
  };
  const release = { decisions: [{ text: 'Allowed fixture statement.' }], omitted: 1 };
  const handle = createProjectMcp(options, {
    async open(...args) { events.push(['open', ...args]); return project; },
    async stage(...args) {
      events.push(['stage', ...args]);
      return { proposalId: 'proposal-fixture-1', extra: 'Private fixture field.' };
    },
    async resume(...args) { events.push(['resume', ...args]); return release; },
    ...overrides,
  });
  return { handle, events, project, release };
}

async function ready(handle) {
  const hello = await handle(initialize());
  assert.equal(hello.result.protocolVersion, '2025-06-18');
  assert.deepEqual(hello.result.capabilities, { tools: {} });
  assert.equal(await handle(initialized), undefined);
}

test('negotiates initialize and lists only the two closed tool schemas', async () => {
  const { handle, events } = fixture();
  assert.equal((await handle(request(0, 'tools/list'))).error.code, -32002);
  const hello = await handle(initialize('1900-01-01'));
  assert.equal(hello.result.protocolVersion, '2025-11-25');
  assert.equal((await handle(request(2, 'tools/list'))).error.code, -32002);
  assert.equal(await handle(initialized), undefined);
  assert.equal((await handle(initialize())).error.code, -32600);
  const { result } = await handle(request(3, 'tools/list'));
  assert.deepEqual(result.tools.map(tool => tool.name), ['project_resume', 'project_capture']);
  assert.ok(result.tools.every(tool => tool.inputSchema.additionalProperties === false));
  assert.deepEqual(result.tools[1].inputSchema.required, ['kind', 'source', 'text']);
  assert.deepEqual(events, []);
});

test('stages a checked single record and returns only the identifier and owner instructions', async () => {
  const { handle, project, events } = fixture();
  await ready(handle);
  const reply = await handle(call('case-stage', 'project_capture', input));
  assert.equal(reply.id, 'case-stage');
  assert.deepEqual(toolValue(reply), {
    proposalId: 'proposal-fixture-1',
    instructions: 'Run node project.mjs approve as the local owner to review this proposal.',
  });
  assert.deepEqual(events, [['open', options, { maxBytes: 8192 }], ['stage', options, project, input]]);
});

test('resume uses the host release helper and exposes its bounded result', async () => {
  const { handle, release, project, events } = fixture({ maxBytes: 512 });
  await ready(handle);
  const reply = await handle(call(2, 'project_resume'));
  assert.deepEqual(toolValue(reply), release);
  assert.doesNotMatch(JSON.stringify(reply), /Private fixture conflict|fixture-access/);
  assert.deepEqual(events, [['open', options, { maxBytes: 512 }], ['resume', options, project]]);
});

test('refuses extra fields, invalid shapes, and requests for owner operations', async () => {
  const { handle, events } = fixture();
  await ready(handle);
  for (const args of [null, [], {}, { ...input, action: 'record' },
    { ...input, credentialPath: 'fixture-override' },
    { ...input, text: 'x'.repeat(513) }, { ...input, kind: 'publish' },
    { ...input, source: 'https://example.invalid/fixture' }]) {
    assert.equal((await handle(call(2, 'project_capture', args))).error.code, -32602);
  }
  for (const args of [{ directory: 'fixture-override' }, { permissions: ['all'] }, null, []]) {
    assert.equal((await handle(call(2, 'project_resume', args))).error.code, -32602);
  }
  assert.equal((await handle({ ...call(2, 'project_resume'), options: {} })).error.code, -32600);
  assert.equal((await handle(call(2, 'project_approve', {}))).error.code, -32602);
  assert.equal((await handle(request(2, 'project/approve'))).error.code, -32601);
  assert.equal(await handle({ jsonrpc: '2.0', method: 'tools/call', params: {
    name: 'project_capture', arguments: input,
  } }), undefined);
  assert.deepEqual(events, []);
});

test('prepareCapture rejects multiline or over-budget serialized proposals before staging', async () => {
  const { handle, events } = fixture();
  await ready(handle);
  for (const text of ['', 'first\nsecond', 'é'.repeat(240), '\\'.repeat(220)]) {
    const reply = await handle(call(2, 'project_capture', { ...input, text }));
    assert.equal(reply.result.isError, true);
  }
  assert.ok(events.length > 0);
  assert.ok(events.every(event => event[0] === 'open'));
});

test('refuses host failures, invalid helper results and oversized releases without leaking details', async () => {
  let mode = 'unavailable';
  const { handle } = fixture({
    maxBytes: 512,
    async open() {
      if (mode === 'unavailable') throw new Error('fixture private path');
      return { brief: { commit } };
    },
    async stage() { throw new Error('fixture private stage detail'); },
    async resume() { return mode === 'overflow' ? { text: 'x'.repeat(512) } : ['invalid fixture result']; },
  });
  await ready(handle);
  const check = reply => {
    assert.equal(reply.result.isError, true);
    assert.equal(reply.result.content[0].text,
      'Project request refused. Check enrollment, access and the current project.');
  };
  check(await handle(call(2, 'project_resume')));
  mode = 'overflow';
  check(await handle(call(3, 'project_resume')));
  mode = 'invalid';
  check(await handle(call(4, 'project_resume')));
  check(await handle(call(5, 'project_capture', input)));
});

test('newline transport handles split UTF-8, rejects invalid frames and stays synchronized', async () => {
  const { handle, events, project } = fixture();
  const unicode = Buffer.from(JSON.stringify(call(5, 'project_capture', { ...input, text: 'Use café blue.' })) + '\n');
  const split = unicode.indexOf(Buffer.from('é')) + 1;
  const outbound = [];
  await serveProjectMcp(Readable.from([
    Buffer.from(JSON.stringify(initialize()) + '\r\n' + JSON.stringify(initialized) + '\n'),
    Buffer.from('not json\n'),
    Buffer.from([0xff, 0x0a]),
    Buffer.alloc(40000, 'x'),
    Buffer.from('\n[]\n' + JSON.stringify(request(4, 'tools/list')) + '\n'),
    unicode.subarray(0, split),
    unicode.subarray(split),
    Buffer.from(JSON.stringify(call(6, 'project_capture', input))),
  ]), new Writable({
    write(chunk, _encoding, callback) {
      outbound.push(chunk.toString());
      callback();
    },
  }), handle);
  const replies = outbound.map(line => {
    assert.ok(line.endsWith('\n'));
    return JSON.parse(line);
  });
  assert.deepEqual(replies.map(reply => reply.error?.code ?? reply.id), [
    1, -32700, -32700, -32700, -32600, 4, 5, -32700,
  ]);
  assert.deepEqual(events.at(-1), ['stage', options, project, { ...input, text: 'Use café blue.' }]);
  assert.equal(events.filter(event => event[0] === 'stage').length, 1);
});

test('entry point speaks stdio in a disposable folder and refuses an unconfigured project', async t => {
  const cwd = await mkdtemp(join(tmpdir(), 'project-mcp-'));
  t.after(() => rm(cwd, { recursive: true, force: true, maxRetries: 5 }));
  const executable = fileURLToPath(new URL('../project-mcp.mjs', import.meta.url));
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !/^pneuma_/i.test(key)));
  const wire = [initialize('2024-11-05'), initialized, request(2, 'tools/list'), call(3, 'project_resume')]
    .map(message => JSON.stringify(message) + '\n').join('');
  const { stdout, stderr } = await new Promise((resolve, reject) => {
    const child = execFile(process.execPath, [executable], { cwd, env, windowsHide: true, timeout: 5000 },
      (err, stdout, stderr) => err ? reject(err) : resolve({ stdout, stderr }));
    child.stdin.on('error', reject);
    child.stdin.end(wire);
  });
  assert.equal(stderr, '');
  const replies = stdout.trimEnd().split('\n').map(line => JSON.parse(line));
  assert.deepEqual(replies.map(reply => reply.id), [1, 2, 3]);
  assert.equal(replies[0].result.protocolVersion, '2024-11-05');
  assert.equal(replies[2].result.isError, true);
});
