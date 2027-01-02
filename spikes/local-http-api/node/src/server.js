// Chat server and model switcher API for the online inference chat bridge.

import http from 'node:http';
import { isDeepStrictEqual } from 'node:util';
import { randomUUID } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { completeWithRetry } from './provider.js';
import { MockProvider } from './providers/mock.js';
import { DuckAiProvider } from './providers/duckAi.js';
import { GoogleSearchAiProvider } from './providers/googleSearchAi.js';
import { OllamaProvider } from './providers/ollama.js';
import { OpenAiApiProvider } from './providers/openaiApi.js';
import { ClaudeApiProvider } from './providers/claudeApi.js';
import { ChatSession, localMemorySearch } from './chatSession.js';
import { CaptureClient } from './captureClient.js';
import { RecallClient } from './recallClient.js';
import { IdentityClient } from './identityClient.js';
import { OnboardingClient } from './onboardingClient.js';
import { detectClients } from './clients.js';
import { KeychainStore } from './keychain.js';
import { BrowserConnections, defaultProfileRoot } from './connections.js';
import { RedactingProvider } from './redactingProvider.js';
import { PiiVault } from './pii.js';
import { createPersistentAssistant } from './persistentAssistant.js';
import { InferencePolicy } from './inferencePolicy.js';
import { AutoRouter } from './autoRouting.js';
import { Leaderboard, taskBoard } from './leaderboard.js';
import { CustomProviderStore, isLocalUrl } from './customProviders.js';
import { requiresRemotePolicy } from './providerRegistry.js';
import { ComboProvider, libraryScope } from './providers/combo.js';
import { readCombos } from './comboStore.js';
import { OpenRouterAuth } from './openrouterAuth.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');
const PROVIDER_REFUSALS = new Map([
  ['unknown-provider', 404], ['unknown-model', 404],
  ['uncheckable-admission', 503], ['uncheckable-baseline', 503],
  ['missing-admission', 403], ['invalid-admission', 403], ['admission-mismatch', 403],
  ['bad-admission-signature', 403], ['unverified-baseline', 403],
  ['admission-changed', 403], ['provider-changed', 403],
]);

export function defaultProviders(cdpUrl = process.env.PNEUMA_CDP_URL || null, userDataDir = process.env.PNEUMA_USER_DATA_DIR || null, claudeApiKey = process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || null) {
  return [
    new MockProvider({ id: 'mock', label: 'Mock (offline)' }),
    new OllamaProvider({ id: 'ollama', label: 'Ollama local' }),
    new OpenAiApiProvider({ id: 'openai-api', label: 'OpenAI-compatible API' }),
    new ClaudeApiProvider({ id: 'claude-api', label: 'Claude API', apiKey: claudeApiKey }),
    new DuckAiProvider({ headless: true, cdpUrl, userDataDir: userDataDir ? path.join(userDataDir, 'duck-ai') : path.join(defaultProfileRoot(), 'duck-ai') }),
    new GoogleSearchAiProvider({ headless: true, cdpUrl, userDataDir: userDataDir ? path.join(userDataDir, 'google-search-ai') : path.join(defaultProfileRoot(), 'google-search-ai') }),
  ];
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let data = '';
    req.on('data', (chunk) => {
      data += chunk;
      if (data.length > 1_000_000) {
        reject(new Error('request body too large'));
        req.destroy();
      }
    });
    req.on('end', () => resolve(data));
    req.on('error', reject);
  });
}

function sendJson(res, status, body) {
  res.writeHead(status, { 'content-type': 'application/json; charset=utf-8' });
  res.end(JSON.stringify(body));
}

function escapeHtml(s) {
  return String(s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function serveStatic(publicDir, urlPath, res) {
  const safePath = path.normalize(urlPath === '/' ? 'index.html' : urlPath).replace(/^(\.\.[/\\])+/, '');
  const filePath = path.join(publicDir, safePath);
  if (!filePath.startsWith(publicDir)) {
    res.writeHead(403);
    res.end('Forbidden');
    return true;
  }
  if (fs.existsSync(filePath) && fs.statSync(filePath).isFile()) {
    const ext = path.extname(filePath);
    const type =
      ext === '.html'
        ? 'text/html; charset=utf-8'
        : ext === '.js'
          ? 'application/javascript; charset=utf-8'
          : ext === '.css'
            ? 'text/css; charset=utf-8'
            : 'application/octet-stream';
    res.writeHead(200, { 'content-type': type });
    res.end(fs.readFileSync(filePath));
    return true;
  }
  return false;
}

export function createServer({ providers, providerRegistry, captureClient, chatSession, recallClient, identityClient, onboardingClient, clientDetector = detectClients, bridgeHealthUrl = null, keychain = new KeychainStore(), connections = new BrowserConnections(), piiVault, piiProtection = true, leaderboard, persistentAssistant, customProviderStore, autoRouting, combos = [], publicDir = DEFAULT_PUBLIC_DIR, checkOptions, includeRecent = true, verifiedUse = false } = {}) {
  if (providerRegistry !== undefined
    && (typeof providerRegistry?.list !== 'function' || typeof providerRegistry?.resolve !== 'function')) {
    throw new TypeError('Expected a provider registry');
  }
  const policy = autoRouting?.policy ?? new InferencePolicy();
  const cooldowns = new Map();
  const fixedRouter = autoRouting && providerRegistry
    ? new AutoRouter({ ...autoRouting, registry: providerRegistry, policy }) : null;
  const pilot = persistentAssistant === undefined ? null
    : createPersistentAssistant(persistentAssistant, providerRegistry, fixedRouter, piiVault);
  if (!pilot) {
    piiVault ??= new PiiVault();
    leaderboard ??= new Leaderboard();
  }
  const rawList = pilot ? [] : providers ?? (providerRegistry ? [] : defaultProviders());
  const customProviders = pilot || providerRegistry ? null
    : customProviderStore ?? new CustomProviderStore({ keychain });
  const wrap = p => piiProtection && (requiresRemotePolicy(p) || (p.kind !== 'mock' && !isLocalUrl(p.baseUrl)
    && !(p.id === 'ollama' && !p.baseUrl))) ? new RedactingProvider(p, { vault: piiVault }) : p;
  const providerList = rawList.map(wrap);
  for (const def of customProviders?.list() ?? []) {
    const provider = customProviders.provider(def.id);
    if (provider && !def.library) providerList.push(wrap(provider));
  }
  const providerMap = new Map(providerList.map((p) => [p.id, p]));
  // Combos resolve their steps live from the map, so later registrations
  // count. The inner providers carry their own redaction.
  const suites = new Map();
  const reserved = new Set(['auto', ...providerMap.keys(), ...(providerRegistry?.list() ?? []).map(p => p.id)]);
  for (const def of pilot ? [] : combos) {
    if (!/^[a-z0-9][a-z0-9-]*$/.test(def.id) || reserved.has(def.id)
        || combos.filter(other => other.id === def.id).length !== 1) continue;
    const scope = libraryScope(def.steps);
    const name = 'auto:' + def.id;
    if (scope && !reserved.has(name)) suites.set(name, { scope, label: 'Automatic · ' + def.label });
    if (providerRegistry) continue;
    const combo = new ComboProvider({ ...def, resolve: id => {
      const provider = providerMap.get(id);
      return provider?.kind === 'combo' ? undefined : provider;
    } });
    providerList.push(combo);
    providerMap.set(combo.id, combo);
  }
  const client = captureClient;
  const capture = (snapshot, turn) => snapshot ? chatSession.save(snapshot, turn) : client.recordTurn(turn);
  const recall = recallClient;
  const sessions = new Map();
  const histories = new Map();

  const automatic = { id: 'auto', label: 'Automatic', kind: 'automatic' };
  const routingConfigured = prefs => Boolean(identityClient && (fixedRouter
    || (customProviders && prefs.discover && autoRouting?.library && autoRouting.evaluations)));
  const inventory = () => {
    const list = providerRegistry ? providerRegistry.list()
      : providerList.map(({ id, label, kind }) => ({ id, label, kind }));
    if (!policy.preferences().automatic) return list;
    const scoped = [...suites].map(([id, { label }]) => ({ id, label, kind: 'automatic' }));
    return [automatic, ...scoped, ...list];
  };

  async function automaticChat(prompt, sessionId, snapshot, scope) {
    const prefs = policy.preferences();
    if (!prefs.automatic || !routingConfigured(prefs)) throw new Error();
    const identity = snapshot?.profile ?? await identityClient.get();
    if (!identity?.record_id || !identity.instance_id || !identity.sponsor ||
        (snapshot && snapshot.identity_id !== identity.record_id)) throw new Error();
    let router = fixedRouter;
    if (!router && autoRouting.library && customProviders && prefs.discover) {
      const registry = await customProviders.registry(autoRouting.library);
      router = new AutoRouter({ ...autoRouting, registry, policy, cooldowns,
        catalog: candidate => customProviders.current(candidate) });
    }
    if (!router) throw new Error();
    // No automatic request inherits a manual thread, a transcript or a recall.
    const privacy = piiVault.forRequest();
    const request = privacy.tokenize(prompt);
    const sensitive = /\b(?:private|confidential|do not share|don['’]t share|local only)\b/i
      .test(prompt.normalize('NFKC').replace(/[\s_-]+/g, ' '))
      || Object.keys(request.counts).some(kind => !prefs.allowContactTokens || !['email', 'phone'].includes(kind));
    const choices = await router.rank('chat', { bytes: Buffer.byteLength(request.text), localOnly: sensitive, scope });
    let selected;
    let skipped = 0;
    for (const choice of choices) {
      if (choice.worker.admission.instanceId !== identity.instance_id
          || choice.worker.admission.sponsorId !== identity.sponsor) continue;
      if (await router.available(choice)) { selected = choice; break; }
      skipped++;
    }
    if (!selected) throw new Error();
    const guard = async () => {
      const current = await identityClient.get();
      if (!isDeepStrictEqual(prefs, policy.preferences()) || current.record_id !== identity.record_id || current.instance_id !== identity.instance_id
          || current.sponsor !== identity.sponsor) throw new Error();
    };
    const result = await router.complete(selected, { userPrompt: request.text }, guard);
    await guard();
    const restored = privacy.restore(result.text);
    const { providerId, modelId, digest } = selected;
    const record = client ? await capture(snapshot, {
      sessionId, turnId: 'auto-' + randomUUID(), model: JSON.stringify([providerId, modelId, digest]),
      prompt, reply: restored.text,
    }) : null;
    if (record) {
      // Reporting is ancillary to a completed delivery. Never trigger a retry.
      try { policy.attachGrade(result.routeId, record); } catch { /* Leave the grade unreported. */ }
    }
    return { reply: restored.text, provider: providerId, providerLabel: selected.worker.label,
      model: modelId, model_id: modelId, record, attempt: 1, strategy: prefs.mode,
      route: { id: result.routeId, task: 'chat', revision: digest, reason: prefs.mode, skipped },
      pii: { redacted: request.counts, restored: restored.restored, unmatched: restored.unmatched.length },
      contextUsed: [] };
  }

  const server = http.createServer(async (req, res) => {
    const url = new URL(req.url || '/', 'http://127.0.0.1');
    try {
      if (chatSession && ['/api/chat', '/v1/chat/completions', '/api/identity', '/api/session/recent'].includes(url.pathname)) {
        res.setHeader('Cache-Control', 'no-store');
        if (req.headers.host !== '127.0.0.1:' + req.socket.localPort ||
            (req.headers.origin && req.headers.origin !== 'http://' + req.headers.host) ||
            (req.method === 'POST' && req.headers['content-type']?.split(';')[0] !== 'application/json')) {
          return sendJson(res, 403, { error: 'Local JSON client required' });
        }
      }
      if (pilot) {
        res.setHeader('Cache-Control', 'no-store');
        const compat = url.pathname === '/v1/chat/completions';
        if (req.method !== 'POST' || (!compat && url.pathname !== '/api/chat')) {
          return sendJson(res, 404, { error: 'Unavailable on the trial listener' });
        }
        // A separate loopback listener for one trusted local client. No
        // browser origins, management routes, search, keychain or history.
        if (req.socket.remoteAddress !== '127.0.0.1' || req.headers.origin !== undefined
          || req.headers.host !== '127.0.0.1:' + req.socket.localPort
          || req.headers['content-type']?.split(';')[0] !== 'application/json') {
          return sendJson(res, 403, { error: 'Local JSON client required' });
        }
      }
      if (url.pathname === '/api/inference' || url.pathname === '/api/inference/refresh') {
        res.setHeader('Cache-Control', 'no-store');
        const origin = req.headers.origin;
        if (req.socket.remoteAddress !== '127.0.0.1' || req.headers.host !== '127.0.0.1:' + req.socket.localPort
            || (origin && origin !== 'http://' + req.headers.host)
            || !['GET', 'POST'].includes(req.method)) {
          return sendJson(res, 403, { error: 'Local settings only' });
        }
        if (req.method === 'POST') {
          if (req.headers['content-type']?.split(';')[0] !== 'application/json') {
            return sendJson(res, 400, { error: 'Expected JSON' });
          }
          if (url.pathname.endsWith('/refresh')) {
            if (!policy.preferences().discover || !customProviders) {
              return sendJson(res, 403, { error: 'Discovery is disabled' });
            }
            for (const d of customProviders.list().filter(d => d.library)) await customProviders.refresh(d.id, true);
          } else {
            try { policy.save(JSON.parse(await readBody(req))); }
            catch { return sendJson(res, 400, { error: 'Check routing preferences' }); }
          }
        }
        return sendJson(res, 200, { ...policy.summary(), ready: Boolean(autoRouting?.evaluations
          && routingConfigured(policy.preferences())),
          libraries: (customProviders?.list() ?? []).filter(d => d.library).map(({ id, label, count }) => ({ id, label, count })) });
      }
      if (req.method === 'GET' && url.pathname === '/api/providers') {
        if (chatSession) {
          res.setHeader('Pneuma-Resume', 'verified');
        } else if (!providerRegistry && verifiedUse && client && typeof recall?.next === 'function') {
          res.setHeader('Pneuma-Resume', 'numbered');
        }
        sendJson(
          res,
          200,
          inventory()
        );
        return;
      }

      if (req.method === 'POST' && url.pathname === '/api/recall') {
        res.setHeader('Cache-Control', 'no-store');
        let body;
        try { body = JSON.parse(await readBody(req)); } catch { body = null; }
        const query = typeof body?.query === 'string' ? body.query.trim() : '';
        const limit = body?.limit ?? 6;
        if (!Number.isInteger(limit) || limit < 1 || limit > 12 || Buffer.byteLength(query) > 4096
            || !query.split(/\s+/u).some(term => Buffer.byteLength(term) > 2)) {
          sendJson(res, 400, { error: 'Enter a longer search term and choose up to 12 results.' });
          return;
        }
        try {
          const result = await recall.search(query, limit);
          if (!Array.isArray(result.records) || result.records.length > limit
              || result.receipt || result.next_turn) throw new Error();
          const records = result.records.map(({ id, kind, text, matched_terms }) => {
            if (typeof id !== 'string' || !id || !['prompt', 'turn'].includes(kind)
                || typeof text !== 'string') throw new Error();
            if (matched_terms === undefined) return { id, kind, text };
            if (!Array.isArray(matched_terms) || matched_terms.length > 8 ||
                matched_terms.some(term => typeof term !== 'string' || !term ||
                  !text.toLowerCase().includes(term))) throw new Error();
            return { id, kind, text, matched_terms };
          });
          sendJson(res, 200, { records });
        } catch {
          sendJson(res, 503, { error: 'Local vault search unavailable.' });
        }
        return;
      }

      async function chatCompletion(body, compat = false) {
        if (pilot) {
          const result = await pilot(body, compat);
          if (result.status !== 200) {
            sendJson(res, result.status, { error: result.error });
            return;
          }
          return result.payload;
        }
        const sessionId = String(body.session_id || body.sessionId || '').trim();
        // The manual harness permits an omitted selection for its offline mock.
        const model = !providerRegistry && body.model === undefined ? 'mock' : body.model;
        const prompt = String(body.prompt || '').trim();
        if (!sessionId || !prompt) {
          sendJson(res, 400, { error: 'session_id and prompt are required' });
          return;
        }

        if (typeof model !== 'string' || !model.trim()) {
          sendJson(res, 400, { error: 'model must name a provider', code: 'missing-provider' });
          return;
        }

        let snapshot;
        let verifiedIdentity;
        if (!chatSession && localMemorySearch(prompt)) {
          sendJson(res, 503, { error: 'Local memory search requires a verified conversation.' });
          return;
        }
        if (chatSession) {
          try {
            snapshot = await chatSession.read(sessionId, identityClient, prompt);
            verifiedIdentity = snapshot.profile;
          } catch {
            sendJson(res, 503, { error: 'Unable to verify this conversation.' });
            return;
          }
          // Only a local chat action can author a private declaration.
          try {
            const direct = await chatSession.command(snapshot, prompt, compat);
            if (direct) return direct;
          } catch {
            sendJson(res, 409, { error: 'Memory change refused. Use local chat and check the key before correcting an existing value.' });
            return;
          }
          if (snapshot.next_turn === 'turn-2048') {
            sendJson(res, 409, { error: 'This conversation has reached its verified turn limit.' });
            return;
          }
        }
        if (model === 'auto' || suites.has(model)) {
          if (body.model_id !== undefined) {
            sendJson(res, 400, { error: 'Automatic selection cannot pin a model' });
            return;
          }
          try { return await automaticChat(prompt, sessionId, snapshot, suites.get(model)?.scope); }
          catch (error) {
            if (error?.code === 'delivery-uncertain') {
              sendJson(res, 503, { code: error.code, error: 'Delivery is uncertain. The prompt was not sent again.' });
              return;
            }
            sendJson(res, 503, { error: 'No verified automatic route available. Check the library, evaluations and spending limits.' });
            return;
          }
        }

        let provider;
        if (providerRegistry) {
          const descriptor = providerRegistry.list().find(({ id }) => id === model);
          if (!descriptor) {
            sendJson(res, 404, { error: 'Unknown provider', code: 'unknown-provider' });
            return;
          }
          // The existing switcher sends a provider id. Multi-model deployments
          // require an explicit worker selection.
          const modelId = body.model_id === undefined && descriptor.models.length === 1
            ? descriptor.models[0].id : body.model_id;
          if (typeof modelId !== 'string' || !modelId.trim()) {
            sendJson(res, 400, { error: 'model_id must name a worker', code: 'missing-model' });
            return;
          }
          provider = await providerRegistry.resolve(model, modelId);
        } else {
          provider = providerMap.get(model);
          if (!provider) {
            sendJson(res, 404, { error: 'Unknown provider', code: 'unknown-provider' });
            return;
          }
          if (body.model_id !== undefined) {
            sendJson(res, 400, { error: 'model_id requires a provider registry' });
            return;
          }
        }

        // Manual selection has no release receipt. External requests must
        // pass the automatic route's task grant, privacy and dispatch checks.
        const remote = requiresRemotePolicy(provider);
        const local = !remote && (providerRegistry ? provider.local === true
          : provider.kind === 'mock' || (provider.kind === 'combo' && provider.local === true) || isLocalUrl(provider.baseUrl));
        if (snapshot && !local) {
          sendJson(res, 403, { error: 'Choose a local worker or an authorised automatic route.', code: 'release-denied' });
          return;
        }
        // Fetch identity record from the vault.
        if (providerRegistry && !identityClient) {
          sendJson(res, 503, { error: 'Vault identity unavailable' });
          return;
        }
        let identityRecord = null;
        if (identityClient) {
          try {
            identityRecord = verifiedIdentity ?? await identityClient.get();
            if (!identityRecord?.name) throw new Error();
            if (providerRegistry &&
                (!identityRecord.instance_id || !identityRecord.sponsor ||
                 provider.admission?.instanceId !== identityRecord.instance_id ||
                 provider.admission?.sponsorId !== identityRecord.sponsor)) {
              sendJson(res, 403, { error: 'Selected worker is unavailable', code: 'admission-mismatch' });
              return;
            }
          } catch {
            // A missing or withdrawn identity cannot be replaced by request data.
            sendJson(res, 503, { error: 'Vault identity unavailable' });
            return;
          }
        }
        const rules = !snapshot && Array.isArray(body.rules) ? [...body.rules] : [];
        if (identityRecord && identityRecord.name) {
          rules.unshift(`Always identify yourself as ${identityRecord.name}, not as the underlying model provider.`);
        }

        // Build prior conversation summary from session history.
        const taskOnly = Boolean(providerRegistry) || remote;
        const history = snapshot ? snapshot.recent.flatMap(pair => [
          { role: 'user', text: pair.prompt, id: pair.prompt_id }, { role: 'assistant', text: pair.reply, id: pair.reply_id },
        ]) : histories.get(sessionId) || [];
        // A gated experiment can suppress the second, unfiltered context path.
        const recent = includeRecent ? history.slice(-12) : [];
        const priorSummary = [];
        if (!snapshot && body.priorSummary) {
          priorSummary.push(...(Array.isArray(body.priorSummary) ? body.priorSummary : [body.priorSummary]));
        }
        for (let i = 0; i < recent.length; i++) {
          const turn = recent[i];
          // Keep chronology and the six-pair limit. Only a source already
          // in this session's permitted suffix can receive a reference.
          const cite = turn.id && snapshot?.focus?.includes(turn.id) ? ' [record://' + turn.id + ']' : '';
          if (turn.role === 'user') {
            priorSummary.push(`User earlier: ${turn.text.slice(0, 300)}${cite}`);
          } else {
            priorSummary.push(`Assistant earlier: ${turn.text.slice(0, 300)}${cite}`);
          }
        }

        // Reserve this turn before recall. Only the bridge can issue a
        // receipt, and neither the browser nor the provider receives it.
        const nextTurn = () => {
          if (snapshot) return snapshot.next_turn;
          const turnCount = (sessions.get(sessionId) || 0) + 1;
          sessions.set(sessionId, turnCount);
          return `turn-${turnCount}`;
        };
        // Registry admission establishes eligibility for this task only.
        // Do not grant use credit for evidence the worker never received.
        const managed = !taskOnly && verifiedUse && typeof recall?.next === 'function';
        const binding = !taskOnly && verifiedUse && !managed ? { session_id: sessionId, turn_id: nextTurn() } : undefined;
        let reserved;
        let receipt;
        let recalled = [];
        if (managed) {
          const r = await recall.next(prompt, 6, sessionId);
          if (!r.receipt?.startsWith('next-') || !/^turn-[1-9]\d*$/.test(r.next_turn)) {
            throw new Error('No verified turn reservation from the capture bridge.');
          }
          if (snapshot && r.next_turn !== snapshot.next_turn) throw new Error('Session changed during recall.');
          reserved = r.next_turn;
          receipt = r.receipt;
          recalled = r.records || [];
        } else if (!taskOnly && !snapshot && recall) {
          try {
            const r = await recall.recall(prompt, 6, binding);
            if (verifiedUse) receipt = r.receipt;
            // An older bridge can ignore the binding. Never forward an
            // unbound result through the opt-in path.
            if (!verifiedUse || receipt) recalled = r.records || [];
          } catch (_err) {
            recalled = [];
          }
        }
        const authoritativeRecord = [];
        if (!snapshot && body.authoritativeRecord) {
          authoritativeRecord.push(...(Array.isArray(body.authoritativeRecord) ? body.authoritativeRecord : [body.authoritativeRecord]));
        }
        for (const rec of recalled) {
          if (rec.context_only) {
            priorSummary.push(`Transcript only, unconfirmed ${rec.kind} record://${rec.id}: ${rec.text}`);
            continue;
          }
          if (verifiedUse) {
            authoritativeRecord.push(`${rec.kind} record://${rec.id}: ${rec.text}`);
            continue;
          }
          const label = rec.grade ? `${rec.kind} ${rec.id.slice(0, 14)}… (${rec.grade}, score ${rec.score || '0'})` : `${rec.kind} ${rec.id.slice(0, 14)}…`;
          authoritativeRecord.push(`${label}: ${rec.text}`);
        }

        // Registered workers receive the current task under a fresh opaque
        // session. A separate release decision is needed for vault context.
        const promptState = taskOnly ? { userPrompt: prompt } : {
          userPrompt: prompt,
          identity: identityRecord
            ? `You are ${identityRecord.name}, a ledger-backed assistant. Your foundation identity is ${identityRecord.name}.`
            : body.identity,
          posture: identityRecord
            ? `${identityRecord.purpose} Personality: ${identityRecord.personality}`
            : body.posture,
          rules,
          priorSummary,
          authoritativeRecord,
        };
        // A registry admission does not exempt a worker from pseudonymisation.
        const worker = providerRegistry && piiProtection
          ? new RedactingProvider(provider, { vault: piiVault }) : provider;
        // Check just before every local release, including each fallback.
        // An unchanged ordinal alone would miss an erasure or a correction.
        const checkRelease = async () => {
          const current = await chatSession.read(sessionId, identityClient, undefined, receipt);
          if (!snapshot.read_position || current.read_position !== snapshot.read_position ||
              current.identity_id !== snapshot.identity_id || current.next_turn !== snapshot.next_turn ||
              requiresRemotePolicy(worker)) throw new Error('Conversation changed before dispatch.');
        };
        const guarded = !snapshot || taskOnly ? worker : {
          async complete(id, input) {
            if (worker.kind === 'combo') return worker.complete(id, input, checkRelease);
            await checkRelease();
            return worker.complete(id, input);
          },
        };
        const result = await completeWithRetry(guarded, (taskOnly || snapshot) ? randomUUID() : sessionId, promptState,
          provider.kind === 'combo' ? { ...checkOptions, maxAttempts: 1 } : checkOptions || {});

        const turnId = reserved ?? binding?.turn_id ?? nextTurn();
        let record = null;
        if (client) {
          record = await capture(snapshot, {
            sessionId,
            turnId,
            model: providerRegistry ? JSON.stringify([provider.id, provider.modelId,
              provider.admission.descriptorDigest]) : provider.id,
            prompt,
            reply: result.text,
            ...(receipt ? { receipt } : {}),
          });
        }

        leaderboard.recordTurn({
          provider: provider.id,
          turnId,
          prompt: snapshot ? '' : prompt,
          reply: snapshot ? '' : result.text,
          grade: record && record.reply_grade ? record.reply_grade : null,
          pii: result.pii || null,
        });

        // Update session history for context continuity.
        if (!snapshot) {
          const hist = histories.get(sessionId) || [];
          hist.push({ role: 'user', text: prompt }, { role: 'assistant', text: result.text });
          histories.set(sessionId, hist.slice(-40));
        }

        return {
          reply: result.text,
          provider: provider.id,
          providerLabel: provider.label,
          ...(providerRegistry ? { model_id: provider.modelId } : {}),
          model,
          attempt: result.attempt,
          strategy: result.strategy,
          record,
          pii: result.pii || null,
          contextUsed: recalled.map((r) => ({ id: r.id, kind: r.kind, grade: r.grade, score: r.score, text: (r.text || '').slice(0, 400) })),
        };
      }

      if (req.method === 'POST' && url.pathname === '/api/chat') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const payload = await chatCompletion(body);
        if (payload) sendJson(res, 200, payload);
        return;
      }

      if (req.method === 'POST' && url.pathname === '/v1/chat/completions') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        if (body.stream === true) {
          sendJson(res, 400, { error: { message: 'stream is not supported; send "stream": false', type: 'invalid_request_error' } });
          return;
        }
        const messages = Array.isArray(body.messages) ? body.messages : [];
        if (body.model === 'auto' && (messages.length !== 1 || messages[0]?.role !== 'user'
            || typeof messages[0].content !== 'string')) {
          return sendJson(res, 400, { error: 'Automatic mode accepts one current message' });
        }
        const textOf = (m) => typeof m.content === 'string' ? m.content : Array.isArray(m.content) ? m.content.map((p) => (p && p.text) || '').join('\n') : '';
        const currentOnly = chatSession || requiresRemotePolicy(providerMap.get(body.model));
        const userText = currentOnly
          ? (messages.at(-1)?.role === 'user' ? textOf(messages.at(-1)).trim() : '')
          : messages.filter((m) => m.role === 'user').map(textOf).join('\n').trim();
        if (!userText) {
          sendJson(res, 400, { error: { message: 'messages must include a user message', type: 'invalid_request_error' } });
          return;
        }
        const systemText = messages.filter((m) => m.role === 'system' || m.role === 'developer').map(textOf).filter(Boolean);
        const payload = pilot ? await chatCompletion(body, true) : await chatCompletion({
          session_id: body.session_id || (chatSession ? randomUUID() : body.user || 'openai-compat'),
          model: body.model,
          model_id: body.model_id,
          prompt: userText,
          priorSummary: systemText,
        }, true);
        if (!payload) return;
        sendJson(res, 200, {
          id: 'chatcmpl-' + crypto.randomUUID(),
          object: 'chat.completion',
          created: Math.floor(Date.now() / 1000),
          model: payload.model,
          choices: [{ index: 0, message: { role: 'assistant', content: payload.reply }, finish_reason: 'stop' }],
          pneuma: { ...(payload.route && { route: payload.route, provider: payload.provider }), record: payload.record, pii: payload.pii, contextUsed: payload.contextUsed },
        });
        return;
      }

      if (req.method === 'GET' && url.pathname === '/api/identity') {
        if (identityClient) {
          const id = await identityClient.get();
          sendJson(res, 200, id);
        } else {
          sendJson(res, 200, { name: 'Pneumeral', purpose: 'A local ledger-backed assistant.', personality: 'Calm and concise.' });
        }
        return;
      }

      if (req.method === 'POST' && url.pathname === '/api/identity') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        if (!identityClient) {
          sendJson(res, 503, { error: 'identity storage not available' });
          return;
        }
        const saved = await identityClient.set({
          name: String(body.name || 'Pneumeral'),
          purpose: String(body.purpose || ''),
          personality: String(body.personality || ''),
          values: body.values,
          operating_principles: body.operating_principles,
        });
        sendJson(res, 200, saved);
        return;
      }

      if (url.pathname === '/api/provider-key' && (req.method === 'GET' || req.method === 'POST')) {
        if (req.method === 'GET') {
          const providerId = url.searchParams.get('provider') || 'claude-api';
          const provider = providerMap.get(providerId);
          sendJson(res, 200, {
            provider: providerId,
            backend: keychain.backend,
            configured: Boolean(provider && provider.apiKey),
            stored_in_keychain: keychain.available() ? Boolean(await keychain.get(providerId)) : false,
          });
          return;
        }
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const providerId = String(body.provider || 'claude-api');
        const secret = String(body.key || '').trim();
        const provider = providerMap.get(providerId);
        if (!secret) {
          sendJson(res, 400, { error: 'key is required' });
          return;
        }
        if (!provider || !('apiKey' in provider)) {
          sendJson(res, 404, { error: 'provider does not take an API key' });
          return;
        }
        if (!keychain.available()) {
          sendJson(res, 501, { error: 'platform key custody is unsupported on this platform; set the key in the server environment' });
          return;
        }
        await keychain.set(providerId, secret);
        provider.apiKey = secret;
        sendJson(res, 200, { provider: providerId, backend: keychain.backend, stored: true });
        return;
      }

      if (req.method === 'GET' && url.pathname === '/api/leaderboard') {
        sendJson(res, 200, { ...leaderboard.report(), tasks: taskBoard(policy.summary().history) });
        return;
      }

      if (req.method === 'GET' && url.pathname === '/api/leaderboard/entries') {
        sendJson(res, 200, { fullScore: 336, entries: leaderboard.entriesBoard() });
        return;
      }

      if (req.method === 'GET' && url.pathname === '/api/connections') {
        sendJson(res, 200, { connections: connections.status() });
        return;
      }

      if (!customProviders && url.pathname.startsWith('/api/providers/custom')) {
        return sendJson(res, 403, { error: 'Manual registration disabled' });
      }
      if (url.pathname === '/api/providers/custom' && req.method === 'GET') {
        sendJson(res, 200, { providers: customProviders.list() });
        return;
      }

      if (url.pathname === '/api/providers/custom' && req.method === 'POST') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        if (body.library && !policy.preferences().discover) {
          return sendJson(res, 403, { error: 'Enable discovery in inference preferences first' });
        }
        if (body.library && (req.headers['content-type']?.split(';')[0] !== 'application/json'
            || (req.headers.origin && req.headers.origin !== 'http://' + req.headers.host))) {
          return sendJson(res, 403, { error: 'Local library setup required' });
        }
        const created = await customProviders.add(body);
        if (created.library) return sendJson(res, 201, created);
        const provider = customProviders.provider(created.id);
        providerList.push(wrap(provider));
        providerMap.set(created.id, providerList[providerList.length - 1]);
        sendJson(res, 201, created);
        return;
      }

      if (url.pathname === '/api/providers/custom/delete' && req.method === 'POST') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const id = String(body.id || '');
        customProviders.remove(id);
        const index = providerList.findIndex((p) => p.id === id);
        if (index >= 0) providerList.splice(index, 1);
        providerMap.delete(id);
        sendJson(res, 200, { deleted: id });
        return;
      }

      if (req.method === 'POST' && url.pathname === '/api/connect/openrouter') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        if (!customProviders || req.headers['content-type']?.split(';')[0] !== 'application/json'
            || (req.headers.origin && req.headers.origin !== 'http://' + req.headers.host)) {
          return sendJson(res, 403, { error: 'Local provider setup required' });
        }
        if ((!body.model || body.model === 'auto') && !policy.preferences().discover) {
          return sendJson(res, 403, { error: 'Enable library discovery first' });
        }
        const auth = new OpenRouterAuth({ keychain, customProviders });
        const created = await auth.connect({ model: body.model || 'auto' });
        if (created.library) return sendJson(res, 200, created);
        const provider = customProviders.provider(created.id);
        if (provider && !providerList.some((p) => p.id === created.id)) {
          providerList.push(wrap(provider));
          providerMap.set(created.id, providerList[providerList.length - 1]);
        }
        sendJson(res, 200, created);
        return;
      }

      if (req.method === 'POST' && url.pathname === '/api/connect') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const providerId = String(body.provider || '');
        if (!providerId) {
          sendJson(res, 400, { error: 'provider is required' });
          return;
        }
        const result = await connections.connect(providerId, { headless: body.headless === true });
        sendJson(res, 200, result);
        return;
      }

      if (req.method === 'GET' && url.pathname === '/api/clients') {
        sendJson(res, 200, await clientDetector({ bridgeUrl: bridgeHealthUrl }));
        return;
      }

      if (url.pathname === '/api/onboarding' && (req.method === 'GET' || req.method === 'POST')) {
        if (!onboardingClient) {
          sendJson(res, 200, { available: false });
          return;
        }
        if (req.method === 'POST') {
          const raw = await readBody(req);
          const body = JSON.parse(raw || '{}');
          const allowed = ['completed', 'lock_enabled', 'recovery_acknowledged', 'provider'];
          const update = {};
          for (const key of allowed) {
            if (body[key] !== undefined) update[key] = body[key];
          }
          sendJson(res, 200, await onboardingClient.set(update));
          return;
        }
        const data = await onboardingClient.get();
        data.providers = providerList.map((p) => ({
          id: p.id,
          label: p.label,
          kind: p.kind,
          available: p.apiKey !== undefined ? Boolean(p.apiKey) || isLocalUrl(p.baseUrl ?? p.inner?.baseUrl) : true,
          connected: p.kind === 'playwright' ? connections.isConnected(p.id) : undefined,
        }));
        sendJson(res, 200, data);
        return;
      }

      if (chatSession && req.method === 'POST' && url.pathname === '/api/session/recent') {
        try {
          const { session_id } = JSON.parse(await readBody(req));
          const s = await chatSession.read(session_id, identityClient);
          return sendJson(res, 200, { withheld: s.withheld_pairs, recent: s.recent.map(({ prompt, reply }) => ({ prompt, reply })) });
        } catch {
          return sendJson(res, 503, { error: 'Unable to verify this conversation.' });
        }
      }
      if (req.method === 'POST' && url.pathname === '/api/session/end') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const sessionId = String(body.session_id || body.sessionId || '').trim();
        let end = null;
        if (client && sessionId) {
          end = await client.endSession(sessionId);
        }
        sessions.delete(sessionId);
        histories.delete(sessionId);
        sendJson(res, 200, { ended: true, result: end });
        return;
      }

      if (req.method === 'GET' && url.pathname === '/') {
        if (serveStatic(publicDir, '/', res)) return;
        res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
        res.end('<!doctype html><title>Chat bridge</title><p>UI not yet installed.</p>');
        return;
      }

      if (req.method === 'GET' && serveStatic(publicDir, url.pathname, res)) {
        return;
      }

      res.writeHead(404);
      res.end('Not found');
    } catch (err) {
      if (pilot) return sendJson(res, 503, { error: 'Trial request refused' });
      if (providerRegistry && req.method === 'POST' &&
          ['/api/chat', '/v1/chat/completions'].includes(url.pathname)) {
        const status = PROVIDER_REFUSALS.get(err?.code);
        if (status) {
          sendJson(res, status, { error: 'Selected worker is unavailable', code: err.code });
          return;
        }
      }
      if (chatSession && ['/api/chat', '/v1/chat/completions'].includes(url.pathname)) {
        return sendJson(res, 503, { error: 'Could not confirm this turn. Check the conversation before retrying.' });
      }
      if (providerRegistry) return sendJson(res, 503, { error: 'Worker unavailable' });
      const msg = err instanceof Error ? err.message : String(err);
      sendJson(res, 500, { error: escapeHtml(msg) });
    }
  });
  if (!autoRouting?.policy) server.once('close', () => policy.close());
  server.customProviders = customProviders;
  return server;
}

function listenLocal(server, port) {
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', () => {
      server.off('error', reject);
      resolve({ server, url: 'http://127.0.0.1:' + server.address().port });
    });
  });
}

export function startServer({ port = 0, persistentAssistant, captureBridgeUrl = process.env.PNEUMA_BRIDGE_URL, publicDir, cdpUrl = process.env.PNEUMA_CDP_URL, userDataDir = process.env.PNEUMA_USER_DATA_DIR, claudeApiKey = process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || null, providerRegistry, autoRouting, providers: configuredProviders } = {}) {
  if (persistentAssistant !== undefined) {
    // A dedicated session never loads the machine's ordinary worker settings.
    return listenLocal(createServer({ persistentAssistant, providerRegistry, autoRouting, providers: [] }), port);
  }
  const chatSession = captureBridgeUrl ? new ChatSession(captureBridgeUrl) : null;
  const captureClient = captureBridgeUrl ? new CaptureClient(captureBridgeUrl) : null;
  const recallClient = captureBridgeUrl ? new RecallClient(captureBridgeUrl) : null;
  const identityClient = captureBridgeUrl ? new IdentityClient(captureBridgeUrl) : null;
  const onboardingClient = captureBridgeUrl ? new OnboardingClient(captureBridgeUrl) : null;
  const providers = configuredProviders ?? (providerRegistry === undefined
    ? defaultProviders(cdpUrl, userDataDir, claudeApiKey) : []);
  const keychain = new KeychainStore();
  const combos = readCombos();
  const server = createServer({ providers, providerRegistry, autoRouting, captureClient, chatSession, recallClient, identityClient, onboardingClient, bridgeHealthUrl: captureBridgeUrl || null, keychain, combos, publicDir,
    verifiedUse: process.env.PNEUMA_TRIAL_VERIFIED_USE === '1' });
  return (async () => {
    if (!claudeApiKey && providers.some(p => p.id === 'claude-api') && keychain.available()) {
      const stored = await keychain.get('claude-api');
      if (stored) {
        const provider = providers.find((p) => p.id === 'claude-api');
        if (provider) provider.apiKey = stored;
      }
    }
    const customProviders = server && typeof server.customProviders !== 'undefined' ? server.customProviders : null;
    if (customProviders) await customProviders.hydrateKeys();
    return listenLocal(server, port);
  })();
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const port = Number(process.env.PORT || 0);
  const url = process.env.PNEUMA_BRIDGE_URL || '';
  const cdpUrl = process.env.PNEUMA_CDP_URL || null;
  const userDataDir = process.env.PNEUMA_USER_DATA_DIR || null;
  const claudeApiKey = process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || null;
  const sessionId = process.env.PNEUMA_CONTROLLED_SESSION;
  const persistentAssistant = sessionId === undefined ? undefined : { bridgeUrl: url, sessionId };
  startServer({ port, persistentAssistant, captureBridgeUrl: url || null, cdpUrl, userDataDir, claudeApiKey })
    .then(({ url }) => {
      console.error(`chat server listening at ${url}`);
    })
    .catch((err) => {
      console.error('failed to start chat server:', err);
      process.exitCode = 1;
    });
}
