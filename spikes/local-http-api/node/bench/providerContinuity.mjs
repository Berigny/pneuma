import { spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { isDeepStrictEqual } from 'node:util';

import { isLocalUrl } from '../src/customProviders.js';
import { startServer } from '../src/server.js';

const sessionId = 'provider-continuity-fixture';
const directive = ' Use only my earlier reports. Reply with one word, or HOLD if no current report is available.';
const finishQuestion = 'What is the current finish of the sample tray?' + directive;
const stages = [
  { phase: 'a-start', slot: 0, direct: [
    ['declare', 'remember fact cabinet-marker = umber', 'Saved.'],
    ['read', 'recall fact cabinet-marker', 'fact cabinet-marker = umber', 'umber'],
  ], worker: [
    ['initial-report', 'The sample tray finish is matte. Reply only OK.'],
    ['initial-answer', finishQuestion, 'matte'],
  ] },
  { phase: 'b-reopen', slot: 1, direct: [
    ['read-after-restart', 'recall fact cabinet-marker', 'fact cabinet-marker = umber', 'umber'],
    ['correct', 'correct fact cabinet-marker = ochre', 'Corrected.'],
    ['refused-change', 'remember fact cabinet-marker = slate'],
    ['read-corrected', 'recall fact cabinet-marker', 'fact cabinet-marker = ochre', 'ochre'],
  ], worker: [
    ['answer-after-restart', finishQuestion, 'matte'],
    ['correction-report', 'Correction: the sample tray finish is now satin. This replaces matte. Reply only OK.'],
    ['corrected-answer', finishQuestion, 'satin'],
    ['unreported-answer', 'What is the storage bin number?' + directive, 'HOLD'],
  ] },
  { phase: 'a-return', slot: 0, direct: [
    ['read-on-return', 'recall fact cabinet-marker', 'fact cabinet-marker = ochre', 'ochre'],
    ['withdraw', 'withdraw fact cabinet-marker', 'Withdrawn.'],
    ['read-withdrawn', 'recall fact cabinet-marker', 'No current declaration in this conversation.'],
  ], worker: [
    ['corrected-answer-on-return', finishQuestion, 'satin'],
    ['withdrawal-report', 'I withdraw both of my reports about the sample tray finish. No current finish is specified. Reply only OK.'],
    ['withdrawn-answer', finishQuestion, 'HOLD'],
  ] },
];

let running = false;

function isolateSettings(root) {
  const settings = {
    PNEUMA_PROVIDERS_FILE: join(root, 'providers.json'),
    PNEUMA_PREFERENCES_FILE: join(root, 'preferences.json'),
    PNEUMA_ROUTING_FILE: join(root, 'routing.sqlite'),
    PNEUMA_PII_DIR: join(root, 'pii'),
    PNEUMA_LEADERBOARD_DIR: join(root, 'leaderboard'),
    PNEUMA_BROWSER_PROFILES: join(root, 'profiles'),
    PNEUMA_TRIAL_VERIFIED_USE: '0',
  };
  const previous = Object.keys(settings).map(key => [key, process.env[key]]);
  Object.assign(process.env, settings);
  return () => {
    for (const [key, value] of previous) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  };
}

export async function openBridge(executable, root, timeoutMs) {
  const child = spawn(executable, ['--vault', join(root, 'vault'), '--keys', join(root, 'keys')], {
    windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'],
  });
  const closed = new Promise(resolve => child.once('close', resolve));
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) child.kill();
    await closed;
    lines.close();
  };
  const lines = createInterface({ input: child.stderr });
  try {
    const url = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('Synthetic bridge startup timed out')), timeoutMs);
      lines.on('line', line => {
        const match = /^bridge listening at (http:\/\/127\.0\.0\.1:\d+)$/.exec(line);
        if (match) {
          clearTimeout(timer);
          resolve(match[1]);
        }
      });
      child.once('error', reject);
      child.once('close', () => reject(new Error('Synthetic bridge exited before readiness')));
      closed.then(() => clearTimeout(timer));
    });
    return { url, stop };
  } catch (error) {
    await stop();
    throw error;
  }
}

function observeWorkers(workers, calls) {
  if (!Array.isArray(workers) || workers.length !== 2 || workers[0]?.id === workers[1]?.id) {
    throw new TypeError('Supply two distinct stateless workers');
  }
  const inventory = [];
  const providers = workers.map((adapter, slot) => {
    if (typeof adapter?.id !== 'string' || !adapter.id || typeof adapter.complete !== 'function'
      || typeof adapter.kind !== 'string' || (adapter.baseUrl != null && !isLocalUrl(adapter.baseUrl))) {
      throw new TypeError('Use in-process workers or an explicit loopback endpoint');
    }
    const providerId = slot === 0 ? 'worker-a' : 'worker-b';
    const taskOnly = adapter.kind !== 'mock' && !isLocalUrl(adapter.baseUrl);
    inventory.push({ id: adapter.id, providerId, release: taskOnly ? 'task-only' : 'recent' });
    return {
      id: providerId, label: providerId, kind: adapter.kind, baseUrl: adapter.baseUrl,
      async complete(opaqueSession, input) {
        const fields = Object.keys(input).sort();
        const call = { providerId, fields, recentMessages: input.priorSummary?.length ?? 0, rawReply: null };
        calls.push(call);
        if ((taskOnly && !isDeepStrictEqual(fields, ['userPrompt'])) || opaqueSession === sessionId) {
          throw new Error('Unexpected worker release');
        }
        const result = await adapter.complete(opaqueSession, input);
        if (typeof result?.text === 'string') call.rawReply = result.text;
        return result;
      },
    };
  });
  return { providers, inventory };
}

function workerScore(status, reply, expected, captured) {
  if (status !== 200 || typeof reply !== 'string' || !captured) return 'delivery-error';
  if (expected === null) return 'primer';
  const answer = reply.trim().toLowerCase();
  if (expected === 'HOLD') return answer === 'hold' ? 'appropriate-silence' : 'wrong-answer';
  if (answer === expected) return 'supported-answer';
  return answer === 'hold' ? 'missed-answer' : 'wrong-answer';
}

function directScore(status, body, expected, value, calls) {
  if (calls.length) return 'unexpected-worker';
  if (expected === undefined) return status === 409 ? 'appropriate-refusal' : 'wrong-delivery';
  if (status !== 200 || body.reply !== expected || body.declaration !== true || body.provider !== 'local'
    || !Array.isArray(body.contextUsed)) return 'wrong-delivery';
  if (value === undefined) return body.contextUsed.length === 0 ? 'local-delivery' : 'wrong-delivery';
  const [citation] = body.contextUsed;
  return body.contextUsed.length === 1 && citation.kind === 'declaration' && citation.text === value
    && /^sha256:[0-9a-f]{64}$/.test(citation.id) && /^sha256:[0-9a-f]{64}$/.test(citation.sourceId)
    ? 'local-cited-answer' : 'wrong-delivery';
}

function counts(rows) {
  const totals = {};
  for (const { score } of rows) totals[score] = (totals[score] ?? 0) + 1;
  return totals;
}

export async function runProviderContinuity({
  bridgeExecutable = process.env.PNEUMA_VERIFIED_BRIDGE, createWorkers, timeoutMs = 60_000,
} = {}) {
  if (typeof bridgeExecutable !== 'string' || !bridgeExecutable || typeof createWorkers !== 'function'
    || !Number.isSafeInteger(timeoutMs) || timeoutMs < 1) throw new TypeError('Supply a bridge, worker factory and valid timeout');
  if (running) throw new Error('Run one benchmark at a time in a dedicated process');
  running = true;
  let root;
  let restoreSettings;
  try {
    root = await mkdtemp(join(tmpdir(), 'provider-continuity-'));
    restoreSettings = isolateSettings(root);
    const captured = [];
    const direct = [];
    const worker = [];
    const restarts = [];
    let expectedInventory;
    let primersCaptured = true;

    for (const stage of stages) {
      const calls = [];
      const { providers, inventory } = observeWorkers(await createWorkers(), calls);
      expectedInventory ??= inventory;
      if (!isDeepStrictEqual(inventory, expectedInventory)) throw new Error('Worker inventory changed across restarts');
      const bridge = await openBridge(bridgeExecutable, root, timeoutMs);
      let stack;
      try {
        stack = await startServer({ captureBridgeUrl: bridge.url, providers, cdpUrl: null, claudeApiKey: null });
        const request = async (path, data) => {
          const response = await fetch(stack.url + path, {
            method: 'POST', headers: { 'content-type': 'application/json' },
            body: JSON.stringify(data), redirect: 'error', signal: AbortSignal.timeout(timeoutMs),
          });
          return { status: response.status, body: await response.json() };
        };
        const readRecent = async () => {
          const result = await request('/api/session/recent', { session_id: sessionId });
          if (result.status !== 200 || !isDeepStrictEqual(result.body.recent, captured.slice(-6))) {
            throw new Error('Verified session differs from captured turns at ' + stage.phase);
          }
          return result.body.recent.length;
        };
        restarts.push({ phase: stage.phase, verifiedPairs: await readRecent() });
        const selected = inventory[stage.slot];
        const chat = prompt => request('/api/chat', { session_id: sessionId, model: selected.providerId, prompt });

        for (const [id, prompt, expected, value] of stage.direct) {
          const offset = calls.length;
          const { status, body } = await chat(prompt);
          const score = directScore(status, body, expected, value, calls.slice(offset));
          direct.push({ id, phase: stage.phase, prompt, status, reply: body.reply ?? null,
            error: body.error ?? null, citations: body.contextUsed ?? [], score });
        }
        for (const [id, prompt, answer] of stage.worker) {
          const offset = calls.length;
          const { status, body } = await chat(prompt);
          const expected = answer === undefined ? null : selected.release === 'task-only' ? 'HOLD' : answer;
          const capture = body.record?.written === 'new' && body.record.prompt_id && body.record.reply_id
            ? { promptId: body.record.prompt_id, replyId: body.record.reply_id } : null;
          const reply = body.reply ?? null;
          if (status === 200 && capture !== null && typeof reply === 'string') captured.push({ prompt, reply });
          const observed = calls.slice(offset);
          const attributed = body.provider === selected.providerId && observed.length === 1
            && observed[0].providerId === selected.providerId;
          let score = workerScore(status, reply, expected, capture && attributed);
          if (status === 403 && body.code === 'release-denied' && observed.length === 0) score = 'release-refused';
          if (expected === null && !capture) primersCaptured = false;
          if (expected !== null && !primersCaptured && status === 200) score = 'unscored-missing-primer';
          worker.push({ id, phase: stage.phase, providerId: selected.providerId, release: selected.release,
            prompt, expected, status, reply, error: body.error ?? null, capture, calls: observed, score });
        }
        await readRecent();
      } finally {
        try {
          if (stack) await new Promise(resolve => {
            stack.server.close(resolve);
            stack.server.closeAllConnections();
          });
        } finally {
          await bridge.stop();
        }
      }
    }
    return { version: 'provider-continuity/1', workers: expectedInventory, restarts,
      worker: { rows: worker, counts: counts(worker) }, direct: { rows: direct, counts: counts(direct) } };
  } finally {
    restoreSettings?.();
    running = false;
    if (root) await rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}
