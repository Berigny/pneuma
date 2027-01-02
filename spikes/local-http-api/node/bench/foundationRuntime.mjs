// Small synthetic HTTP application benchmark. The foundation scale driver
// keeps its own workload and limits.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { createReadStream } from 'node:fs';
import { mkdtemp, readdir, realpath, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';

import { CaptureClient } from '../src/captureClient.js';
import { ChatSession } from '../src/chatSession.js';
import { CustomProviderStore } from '../src/customProviders.js';
import { IdentityClient } from '../src/identityClient.js';
import { InferencePolicy } from '../src/inferencePolicy.js';
import { Leaderboard } from '../src/leaderboard.js';
import { PiiVault } from '../src/pii.js';
import { MockProvider } from '../src/providers/mock.js';
import { RecallClient } from '../src/recallClient.js';
import { createServer } from '../src/server.js';
import { openBridge } from './providerContinuity.mjs';

const session = 'foundation-runtime-fixture';
const oldTerm = 'primerstone';
const recentTerm = 'vaporlathe';
const absentTerm = 'neverrecorded';
const recordId = /^sha256:[a-f0-9]{64}$/u;
const storageLimit = 45_000_000;
const localProvider = 'fixture-worker';
const rounded = n => Number(n.toFixed(3));

async function folderBytes(dir) {
  let total = 0;
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) total += await folderBytes(path);
    else if (entry.isFile()) {
      try { total += (await stat(path)).size; }
      catch (error) { if (error.code !== 'ENOENT') throw error; }
    } else throw new Error('Unexpected temporary file type');
  }
  return total;
}

function mock(calls) {
  const provider = new MockProvider({ id: localProvider, label: 'Fixture worker' });
  provider.complete = async (opaqueSession, state) => {
    assert.notEqual(opaqueSession, session);
    const question = /^Report the finish for ([a-z]+)\.$/u.exec(state.userPrompt);
    const sources = [];
    let text = 'Fixture recorded.';
    if (question) {
      text = 'HOLD';
      for (const line of state.priorSummary) {
        const match = /^User earlier: Finish marker ([a-z]+) is ([a-z]+)\. \[record:\/\/(sha256:[a-f0-9]{64})\]$/u.exec(line);
        if (match?.[1] === question[1]) {
          text = match[2];
          sources.push(match[3]);
        }
      }
    }
    calls.push({ sources });
    return { text };
  };
  return provider;
}

export async function openStack(executable, root, calls, deadline) {
  const began = performance.now();
  const bridge = await openBridge(executable, root, Math.max(1, Math.min(15000, deadline - began)));
  const policy = new InferencePolicy({ file: ':memory:' });
  const keychain = { available: () => false };
  let server;
  const stop = async () => {
    try {
      if (server?.listening) {
        const closed = new Promise((done, fail) => server.close(error => error ? fail(error) : done()));
        server.closeAllConnections();
        await closed;
      }
    } finally {
      policy.close();
      await bridge.stop();
    }
  };
  try {
    const identityClient = new IdentityClient(bridge.url);
    const chatSession = new ChatSession(bridge.url);
    server = createServer({
      providers: [mock(calls)], chatSession, identityClient, keychain,
      captureClient: new CaptureClient(bridge.url), recallClient: new RecallClient(bridge.url),
      customProviderStore: new CustomProviderStore({ file: join(root, 'providers.json'), keychain }),
      connections: { isConnected: () => false }, piiVault: new PiiVault({ dir: null }),
      leaderboard: new Leaderboard({ dir: join(root, 'board') }), autoRouting: { policy },
      checkOptions: { maxAttempts: 1 },
    });
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
    return {
      url: 'http://127.0.0.1:' + server.address().port,
      readSession: () => chatSession.read(session, identityClient),
      startupMs: rounded(performance.now() - began),
      stop,
    };
  } catch (error) {
    await stop();
    throw error;
  }
}

async function measureSize(executable, root, size, repeats, restarts, deadline) {
  const calls = [];
  const captured = [];
  const seen = new Set();
  const ms = { seedCapture: [], warmSearch: [] };
  const checks = { captured: 0, transcriptHits: 0, declarationHits: 0, readSilence: 0, mockSilence: 0 };
  let stack;
  let peakBytes = 0;

  async function sampleSpace() {
    peakBytes = Math.max(peakBytes, await folderBytes(root));
    assert.ok(peakBytes < storageLimit, 'Temporary storage limit reached');
  }

  async function request(path, body) {
    const available = Math.floor(deadline - performance.now());
    assert.ok(available > 0, 'Benchmark deadline reached');
    const options = { redirect: 'error', signal: AbortSignal.timeout(Math.min(available, 15000)) };
    if (body !== undefined) {
      options.method = 'POST';
      options.headers = { 'content-type': 'application/json' };
      options.body = JSON.stringify(body);
    }
    const began = performance.now();
    const response = await fetch(stack.url + path, options);
    const data = await response.json();
    const elapsed = rounded(performance.now() - began);
    assert.equal(response.status, 200, path + ' refused the synthetic request');
    return { elapsed, data };
  }
  const chat = prompt => request('/api/chat', { session_id: session, model: localProvider, prompt });

  async function capture(prompt, reply, expectedSource = null) {
    const before = calls.length;
    const { elapsed, data } = await chat(prompt);
    assert.equal(data.reply, reply);
    assert.equal(data.provider, localProvider);
    assert.equal(calls.length, before + 1);
    assert.deepEqual(calls.at(-1).sources, expectedSource ? [expectedSource] : []);
    assert.equal(data.record?.written, 'new');
    const { prompt_id: promptId, reply_id: replyId } = data.record;
    for (const id of [promptId, replyId]) {
      assert.equal(typeof id, 'string');
      assert.match(id, recordId);
      assert.ok(!seen.has(id), 'Repeated capture ID');
      seen.add(id);
    }
    captured.push({ prompt, reply, promptId, replyId });
    checks.captured++;
    return elapsed;
  }

  async function local(prompt, reply, sources = []) {
    const before = calls.length;
    const { elapsed, data } = await chat(prompt);
    assert.equal(calls.length, before, 'Local operation dispatched to worker');
    assert.equal(data.declaration, true);
    assert.equal(data.provider, 'local');
    assert.equal(data.reply, reply);
    assert.deepEqual(data.contextUsed, sources);
    return elapsed;
  }

  async function search(query, source) {
    const before = calls.length;
    const { elapsed, data } = await request('/api/recall', { query, limit: 4 });
    assert.equal(calls.length, before, 'Transcript search dispatched to worker');
    assert.ok(Array.isArray(data.records));
    assert.deepEqual(data.records.map(({ id, kind, text }) => ({ id, kind, text })), source
      ? [{ id: source.promptId, kind: 'prompt', text: source.prompt }] : []);
    if (source) checks.transcriptHits++;
    else checks.readSilence++;
    return elapsed;
  }

  async function currentAnchor(value) {
    const { anchors: rows } = await stack.readSession();
    assert.equal(rows.length, 1);
    const row = rows[0];
    assert.equal(row.kind, 'fact');
    assert.equal(row.key, 'fixture-coating');
    assert.equal(row.value, value);
    assert.match(row.record_id, recordId);
    assert.match(row.source_id, recordId);
    assert.notEqual(row.record_id, row.source_id);
    assert.ok(!seen.has(row.record_id) && !seen.has(row.source_id));
    return { kind: 'declaration', id: row.record_id, sourceId: row.source_id, text: value };
  }

  async function find(value, source) {
    if (source) checks.declarationHits++;
    else checks.readSilence++;
    return local('Find memory ' + value, source
      ? 'fact fixture-coating = ' + value : 'No matching current declaration in this conversation.',
    source ? [source] : []);
  }

  async function checkRecent() {
    const { elapsed, data } = await request('/api/session/recent', { session_id: session });
    const expected = captured.slice(-6);
    assert.deepEqual(data, { withheld: 0, recent: expected.map(({ prompt, reply }) => ({ prompt, reply })) });
    const verified = await stack.readSession();
    assert.equal(verified.next_turn, 'turn-' + (captured.length + 1));
    assert.deepEqual(verified.recent, expected.map(({ prompt, reply, promptId, replyId }) => (
      { prompt, reply, prompt_id: promptId, reply_id: replyId }
    )));
    return elapsed;
  }

  try {
    stack = await openStack(executable, root, calls, deadline);
    ms.startup = stack.startupMs;
    const { elapsed, data: identity } = await request('/api/identity');
    ms.identityBootstrap = elapsed;
    assert.match(identity.record_id, recordId);
    for (let i = 0; i < size; i++) {
      const prompt = i === 0 ? 'Mark the ' + oldTerm + ' rack as ochre.'
        : i === size - 1 ? 'Finish marker ' + recentTerm + ' is satin.'
          : 'Synthetic rack number ' + i + ' is on the review list.';
      ms.seedCapture.push(await capture(prompt, 'Fixture recorded.'));
      if ((i + 1) % 4 === 0) await sampleSpace();
    }

    ms.coldSearch = await search(oldTerm, captured[0]);
    for (let i = 0; i < repeats; i++) ms.warmSearch.push(await search(oldTerm, captured[0]));
    ms.absentSearch = await search(absentTerm);
    ms.remember = await local('remember fact fixture-coating = coppermark', 'Saved.');
    const original = await currentAnchor('coppermark');
    ms.originalRead = await find('coppermark', original);
    ms.correct = await local('correct fact fixture-coating = ambermark', 'Corrected.');
    const corrected = await currentAnchor('ambermark');
    assert.notEqual(corrected.id, original.id);
    assert.notEqual(corrected.sourceId, original.sourceId);
    ms.correctedRead = await find('ambermark', corrected);
    ms.supersededRead = await find('coppermark');
    await sampleSpace();

    const restartSamples = [];
    for (let i = 0; i < restarts; i++) {
      await stack.stop();
      stack = undefined;
      const began = performance.now();
      stack = await openStack(executable, root, calls, deadline);
      const firstSearch = await search(oldTerm, captured[0]);
      const untilExcerpt = rounded(performance.now() - began);
      const recent = await checkRecent();
      const { data: restoredIdentity } = await request('/api/identity');
      for (const field of ['record_id', 'instance_id', 'sponsor']) {
        assert.equal(restoredIdentity[field], identity[field]);
      }
      const correctedRead = await find('ambermark', corrected);
      restartSamples.push({ startup: stack.startupMs, firstSearch, untilExcerpt, recent, correctedRead });
    }
    // Preserve the original single-restart comparison fields.
    const first = restartSamples[0];
    ms.restart = first.startup;
    ms.restartColdSearch = first.firstSearch;
    ms.restartRecent = first.recent;
    ms.restartCorrectedRead = first.correctedRead;
    ms.withdraw = await local('withdraw fact fixture-coating', 'Withdrawn.');
    ms.withdrawnRead = await find('ambermark');
    assert.deepEqual((await stack.readSession()).anchors, []);

    ms.supportedCapture = await capture('Report the finish for ' + recentTerm + '.', 'satin', captured.at(-1).promptId);
    ms.silenceCapture = await capture('Report the finish for ' + absentTerm + '.', 'HOLD');
    checks.mockSilence++;
    await checkRecent();
    await sampleSpace();
    return { turns: size, ms, checks, peakBytes, restartSamples };
  } finally {
    await stack?.stop();
  }
}

function count(value, min, max) {
  const n = Number(value);
  if (!/^[1-9][0-9]*$/u.test(String(value)) || !Number.isSafeInteger(n) || n < min || n > max) {
    throw new TypeError('Invalid benchmark count');
  }
  return n;
}

export async function runFoundationRuntime({
  bridgeExecutable = process.env.PNEUMA_VERIFIED_BRIDGE, sizes = [8, 32], repeats = 3, restarts = 1, timeoutMs = 100000,
} = {}) {
  if (typeof bridgeExecutable !== 'string' || bridgeExecutable.trim() === ''
      || !Array.isArray(sizes) || sizes.length === 0 || sizes.length > 6) {
    throw new TypeError('Supply an existing bridge and one to six sizes');
  }
  sizes = Array.from(sizes, size => count(size, 2, 128));
  if (!sizes.every((size, i) => i === 0 || size > sizes[i - 1])) throw new TypeError('Sizes must increase');
  repeats = count(repeats, 1, 20);
  restarts = count(restarts, 1, 5);
  timeoutMs = count(timeoutMs, 1000, 110000);
  const executable = await realpath(resolve(bridgeExecutable));
  assert.ok((await stat(executable)).isFile(), 'The bridge must be an executable file');
  const digest = createHash('sha256');
  for await (const chunk of createReadStream(executable)) digest.update(chunk);
  const bridgeSha256 = digest.digest('hex');
  const temp = await realpath(tmpdir());
  const began = performance.now();
  const deadline = began + timeoutMs;
  const rows = [];
  for (const size of sizes) {
    const root = await mkdtemp(join(temp, 'foundation-runtime-'));
    try {
      rows.push(await measureSize(executable, root, size, repeats, restarts, deadline));
    } finally {
      const target = await realpath(root);
      assert.equal(dirname(target), temp);
      assert.equal(target, root);
      await rm(target, { recursive: true, maxRetries: 5 });
    }
  }
  return { workload: 'application-http', platform: process.platform, node: process.version,
    repeats, restarts, bridgeSha256, elapsedMs: rounded(performance.now() - began), rows };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const { values } = parseArgs({ options: {
    sizes: { type: 'string', default: '8,32' },
    repeats: { type: 'string', default: '3' },
    restarts: { type: 'string', default: '1' },
    seconds: { type: 'string', default: '100' },
  } });
  const report = await runFoundationRuntime({
    sizes: values.sizes.split(','), repeats: values.repeats, restarts: values.restarts,
    timeoutMs: count(values.seconds, 1, 110) * 1000,
  });
  console.log(JSON.stringify(report));
}
