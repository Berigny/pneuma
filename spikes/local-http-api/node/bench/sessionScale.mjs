import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { createReadStream } from 'node:fs';
import { mkdtemp, readdir, realpath, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { createInterface } from 'node:readline';
import { parseArgs } from 'node:util';

const session = 'scale-session';
const otherSession = 'separate-session';
const replayVersion = 'chat-session/2';
const storageLimit = 80_000_000;

const { values: options } = parseArgs({ options: {
  sizes: { type: 'string', default: '8,64,256,512' },
  samples: { type: 'string', default: '3' },
  seconds: { type: 'string', default: '255' },
} });
const integer = (text, max) => {
  const n = Number(text);
  assert.ok(/^[1-9][0-9]*$/.test(text) && Number.isSafeInteger(n) && n <= max, 'Invalid option');
  return n;
};
const samples = integer(options.samples, 15);
const seconds = integer(options.seconds, 1800);
const sizes = options.sizes.split(',').map(text => integer(text, 2047 - samples - 1));
assert.ok(sizes.every((n, i) => i === 0 || n > sizes[i - 1] + samples),
  'Sizes must increase, leaving room for measured appends');
assert.ok(process.env.PNEUMA_VERIFIED_BRIDGE, 'Set PNEUMA_VERIFIED_BRIDGE to the local executable');
const binary = resolve(process.env.PNEUMA_VERIFIED_BRIDGE);
const digest = createHash('sha256');
for await (const chunk of createReadStream(binary)) digest.update(chunk);
const temporary = await realpath(tmpdir());
const root = await mkdtemp(join(temporary, 'pneuma-session-scale-'));
const deadline = AbortSignal.timeout(seconds * 1000);
const millis = elapsed => Number(elapsed.toFixed(3));
const report = row => console.log(JSON.stringify(row));

let child;
let closed;
let origin;
let peakSampledBytes = 0;
let progress = 0;
const expected = [];
let fixedIdentity;

async function folderBytes(path) {
  let bytes = 0;
  for (const entry of await readdir(path, { withFileTypes: true })) {
    const file = join(path, entry.name);
    if (entry.isDirectory()) bytes += await folderBytes(file);
    else if (entry.isFile()) {
      // SQLite may rotate one of its files while it has the directory open.
      try { bytes += (await stat(file)).size; }
      catch (error) { if (error.code !== 'ENOENT') throw error; }
    } else {
      throw new Error('Unexpected temporary file type');
    }
  }
  return bytes;
}

async function checkSpace() {
  const bytes = await folderBytes(root);
  peakSampledBytes = Math.max(bytes, peakSampledBytes);
  assert.ok(bytes < storageLimit, 'Temporary storage limit reached');
  return bytes;
}

async function start() {
  deadline.throwIfAborted();
  const began = performance.now();
  const env = { TEMP: root, TMP: root, TMPDIR: root };
  if (process.env.SystemRoot) env.SystemRoot = process.env.SystemRoot;
  child = spawn(binary, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')], {
    cwd: root, env, windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'],
  });
  let spawnError;
  child.on('error', error => { spawnError = error; });
  closed = new Promise(done => child.once('close', done));
  const stderr = createInterface({ input: child.stderr });
  const [line] = await Promise.race([
    once(stderr, 'line', { signal: AbortSignal.any([deadline, AbortSignal.timeout(45000)]) }),
    closed.then(code => { throw spawnError ?? new Error('Bridge stopped before ready (' + code + ')'); }),
  ]);
  const address = /^bridge listening at (http:\/\/127\.0\.0\.1:\d+)$/.exec(line);
  assert.ok(address, 'Bridge did not announce a loopback listener');
  origin = address[1];
  return millis(performance.now() - began);
}

async function stop() {
  if (!child) return;
  if (child.exitCode === null && child.signalCode === null) child.kill();
  await closed;
  child = undefined;
  origin = undefined;
}

async function call(path, body, expectedStatus = 200) {
  deadline.throwIfAborted();
  const options = { redirect: 'error', signal: AbortSignal.any([deadline, AbortSignal.timeout(45000)]) };
  if (body !== undefined) {
    options.method = 'POST';
    options.headers = { 'content-type': 'application/json' };
    options.body = JSON.stringify(body);
  }
  const start = performance.now();
  const response = await fetch(origin + path, options);
  const bytes = await response.text();
  const data = JSON.parse(bytes);
  const ms = millis(performance.now() - start);
  assert.equal(response.status, expectedStatus, path + ' refused or accepted unexpectedly: ' + (data.error ?? ''));
  if (expectedStatus !== 200) assert.equal(typeof data.error, 'string');
  return { data, ms };
}

async function identity() {
  const { data, ms } = await call('/identity');
  const version = [data.instance_id, data.record_id, data.sponsor];
  assert.ok(version.every(value => typeof value === 'string' && value.length > 0));
  fixedIdentity ??= version;
  assert.deepEqual(version, fixedIdentity);
  return ms;
}

function turn(n) {
  return {
    session_id: session, turn_id: 'turn-' + n, model: 'fixture-worker',
    prompt: 'What is the position of the test panel for cycle ' + n + '?',
    reply: 'The synthetic panel for cycle ' + n + ' is on the middle rack.',
  };
}

async function capture(path, position) {
  const request = turn(expected.length + 1);
  const { data, ms } = await call(path, position === undefined
    ? request : { read_position: position, turn: request });
  assert.equal(data.written, 'new');
  assert.ok([data.prompt_id, data.reply_id].every(id => typeof id === 'string' && id.length > 0));
  assert.notEqual(data.prompt_id, data.reply_id);
  expected.push({
    prompt: request.prompt, reply: request.reply, prompt_id: data.prompt_id, reply_id: data.reply_id,
  });
  return ms;
}

async function snapshot(sessionId = session) {
  const { data, ms } = await call('/chat/session', { session_id: sessionId });
  assert.equal(data.replay_version, replayVersion);
  assert.equal(data.session_id, sessionId);
  assert.equal(data.identity_id, fixedIdentity[1]);
  assert.equal(data.next_turn, 'turn-' + (sessionId === session ? expected.length + 1 : 1));
  assert.ok(typeof data.read_position === 'string' && data.read_position.length > 0);
  assert.deepEqual(data.recent, sessionId === session ? expected.slice(-6) : []);
  assert.deepEqual(data.anchors, []);
  return { data, ms };
}

async function checkGuards(stale, current) {
  assert.notEqual(current.read_position, stale.read_position);
  const next = turn(expected.length + 1);
  const across = await snapshot(otherSession);
  assert.notEqual(across.data.read_position, current.read_position);
  const guard = (read_position, turn) => call('/chat/turn', { read_position, turn }, 400);
  const staleMs = (await guard(stale.read_position, next)).ms;
  const wrongOrdinalMs = (await guard(current.read_position, { ...next, turn_id: stale.next_turn })).ms;
  const otherSessionMs = (await guard(current.read_position, { ...next, session_id: otherSession, turn_id: 'turn-1' })).ms;
  assert.deepEqual((await snapshot()).data, current);
  assert.deepEqual((await snapshot(otherSession)).data, across.data);
  return { staleMs, wrongOrdinalMs, otherSessionMs };
}

try {
  report({ type: 'setup', sizes, samples, seconds, node: process.version,
    platform: process.platform, bridgeSha256: digest.digest('hex'), storageLimit });
  await start();
  await identity();

  for (const size of sizes) {
    const began = performance.now();
    while (expected.length < size) {
      await capture('/record-turn');
      if (expected.length % 8 === 0) await checkSpace();
    }
    const seedMs = millis(performance.now() - began);

    const coldStartupMs = [];
    const coldReadMs = [];
    const warmIdentityMs = [];
    const warmReadMs = [];
    const warmAppendMs = [];
    let cut;
    for (let i = 0; i < samples; i++) {
      await stop();
      coldStartupMs.push(await start());
      const read = await snapshot();
      coldReadMs.push(read.ms);
      if (cut) assert.deepEqual(read.data, cut);
      cut = read.data;
    }
    for (let i = 0; i < samples; i++) {
      warmIdentityMs.push(await identity());
      const read = await snapshot();
      warmReadMs.push(read.ms);
      assert.deepEqual(read.data, cut);
    }

    await stop();
    const coldAppendStartupMs = await start();
    const coldAppendMs = await capture('/chat/turn', cut.read_position);
    const guardTimesMs = await checkGuards(cut, (await snapshot()).data);
    for (let i = 0; i < samples; i++) {
      warmAppendMs.push(await capture('/chat/turn', (await snapshot()).data.read_position));
    }
    await snapshot();
    const sampledBytes = await checkSpace();
    progress = size;
    report({ type: 'size', size, seedMs, coldStartupMs, coldReadMs, warmIdentityMs, warmReadMs,
      coldAppendStartupMs, coldAppendMs, warmAppendMs, guardTimesMs, sampledBytes });
  }
  report({ type: 'complete', progress, turns: expected.length, peakSampledBytes });
} catch (error) {
  report({ type: 'incomplete', progress, turns: expected.length, peakSampledBytes, error: error.message });
  process.exitCode = 1;
} finally {
  await stop();
  const target = await realpath(root);
  assert.equal(dirname(target), temporary);
  assert.ok(target === root || target.toLowerCase() === root.toLowerCase());
  await rm(target, { recursive: true, maxRetries: 5 });
}
