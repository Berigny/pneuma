// Chat server and model switcher API for the online inference chat bridge.

import http from 'node:http';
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
import { CaptureClient } from './captureClient.js';
import { RecallClient } from './recallClient.js';
import { IdentityClient } from './identityClient.js';
import { OnboardingClient } from './onboardingClient.js';
import { detectClients } from './clients.js';
import { KeychainStore } from './keychain.js';
import { BrowserConnections, defaultProfileRoot } from './connections.js';
import { RedactingProvider } from './redactingProvider.js';
import { PiiVault } from './pii.js';
import { Leaderboard } from './leaderboard.js';
import { CustomProviderStore, isLocalUrl } from './customProviders.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_PUBLIC_DIR = path.resolve(__dirname, '..', '..', 'public');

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

export function createServer({ providers, captureClient, recallClient, identityClient, onboardingClient, clientDetector = detectClients, bridgeHealthUrl = null, keychain = new KeychainStore(), connections = new BrowserConnections(), piiVault = new PiiVault(), piiProtection = true, leaderboard = new Leaderboard(), customProviderStore = null, publicDir = DEFAULT_PUBLIC_DIR, checkOptions, includeRecent = true, verifiedUse = false } = {}) {
  const customProviders = customProviderStore || new CustomProviderStore({ keychain });
  const server = createServerImpl(...arguments);
  server.customProviders = customProviders;
  return server;
}

function createServerImpl({ providers, captureClient, recallClient, identityClient, onboardingClient, clientDetector = detectClients, bridgeHealthUrl = null, keychain = new KeychainStore(), connections = new BrowserConnections(), piiVault = new PiiVault(), piiProtection = true, leaderboard = new Leaderboard(), customProviderStore = null, publicDir = DEFAULT_PUBLIC_DIR, checkOptions, includeRecent = true, verifiedUse = false } = {}) {
  const customProviders = customProviderStore || new CustomProviderStore({ keychain });
  const rawList = providers || defaultProviders();
  const wrap = (p) => (
    piiProtection && p.kind !== 'mock' && p.id !== 'ollama' && !isLocalUrl(p.baseUrl) ? new RedactingProvider(p, { vault: piiVault }) : p
  );
  const providerList = rawList.map(wrap);
  for (const def of customProviders.list()) {
    const provider = customProviders.provider(def.id);
    if (provider) providerList.push(wrap(provider));
  }
  const providerMap = new Map(providerList.map((p) => [p.id, p]));
  const client = captureClient;
  const recall = recallClient;
  const sessions = new Map();
  const histories = new Map();

  return http.createServer(async (req, res) => {
    const url = new URL(req.url || '/', 'http://127.0.0.1');
    try {
      if (req.method === 'GET' && url.pathname === '/api/providers') {
        if (verifiedUse && client && typeof recall?.next === 'function') {
          res.setHeader('Pneuma-Resume', 'numbered');
        }
        sendJson(
          res,
          200,
          providerList.map((p) => ({ id: p.id, label: p.label, kind: p.kind }))
        );
        return;
      }

      async function chatCompletion(body) {
        const sessionId = String(body.session_id || body.sessionId || '').trim();
        const model = String(body.model || 'mock').trim();
        const prompt = String(body.prompt || '').trim();
        if (!sessionId || !prompt) {
          sendJson(res, 400, { error: 'session_id and prompt are required' });
          return;
        }

        const provider = providerMap.get(model) || providerList[0];

        // Fetch identity record from the vault.
        let identityRecord = null;
        if (identityClient) {
          try {
            identityRecord = await identityClient.get();
          } catch (_err) {
            identityRecord = null;
          }
        }
        const rules = Array.isArray(body.rules) ? [...body.rules] : [];
        if (identityRecord && identityRecord.name) {
          rules.unshift(`Always identify yourself as ${identityRecord.name}, not as the underlying model provider.`);
        }

        // Build prior conversation summary from session history.
        const history = histories.get(sessionId) || [];
        // A gated experiment can suppress the second, unfiltered context path.
        const recent = includeRecent ? history.slice(-12) : [];
        const priorSummary = [];
        if (body.priorSummary) {
          priorSummary.push(...(Array.isArray(body.priorSummary) ? body.priorSummary : [body.priorSummary]));
        }
        for (let i = 0; i < recent.length; i++) {
          const turn = recent[i];
          if (turn.role === 'user') {
            priorSummary.push(`User earlier: ${turn.text.slice(0, 300)}`);
          } else {
            priorSummary.push(`Assistant earlier: ${turn.text.slice(0, 300)}`);
          }
        }

        // Reserve this turn before recall. Only the bridge can issue a
        // receipt, and neither the browser nor the provider receives it.
        const nextTurn = () => {
          const turnCount = (sessions.get(sessionId) || 0) + 1;
          sessions.set(sessionId, turnCount);
          return `turn-${turnCount}`;
        };
        const managed = verifiedUse && typeof recall?.next === 'function';
        const binding = verifiedUse && !managed ? { session_id: sessionId, turn_id: nextTurn() } : undefined;
        let reserved;
        let receipt;
        let recalled = [];
        if (managed) {
          const r = await recall.next(prompt, 6, sessionId);
          if (!r.receipt?.startsWith('next-') || !/^turn-[1-9]\d*$/.test(r.next_turn)) {
            throw new Error('No verified turn reservation from the capture bridge.');
          }
          reserved = r.next_turn;
          receipt = r.receipt;
          recalled = r.records || [];
        } else if (recall) {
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
        if (body.authoritativeRecord) {
          authoritativeRecord.push(...(Array.isArray(body.authoritativeRecord) ? body.authoritativeRecord : [body.authoritativeRecord]));
        }
        for (const rec of recalled) {
          if (verifiedUse) {
            authoritativeRecord.push(`${rec.kind} record://${rec.id}: ${rec.text}`);
            continue;
          }
          const label = rec.grade ? `${rec.kind} ${rec.id.slice(0, 14)}… (${rec.grade}, score ${rec.score || '0'})` : `${rec.kind} ${rec.id.slice(0, 14)}…`;
          authoritativeRecord.push(`${label}: ${rec.text}`);
        }

        const promptState = {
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
        const result = await completeWithRetry(provider, sessionId, promptState, checkOptions || {});

        const turnId = reserved ?? binding?.turn_id ?? nextTurn();
        let record = null;
        if (client) {
          record = await client.recordTurn({
            sessionId,
            turnId,
            model: provider.id,
            prompt,
            reply: result.text,
            ...(receipt ? { receipt } : {}),
          });
        }

        leaderboard.recordTurn({
          provider: provider.id,
          turnId,
          prompt,
          reply: result.text,
          grade: record && record.reply_grade ? record.reply_grade : null,
          pii: result.pii || null,
        });

        // Update session history for context continuity.
        const hist = histories.get(sessionId) || [];
        hist.push({ role: 'user', text: prompt }, { role: 'assistant', text: result.text });
        histories.set(sessionId, hist.slice(-40));

        return {
          reply: result.text,
          provider: provider.id,
          providerLabel: provider.label,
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
        const textOf = (m) => typeof m.content === 'string' ? m.content : Array.isArray(m.content) ? m.content.map((p) => (p && p.text) || '').join('\n') : '';
        const userText = messages.filter((m) => m.role === 'user').map(textOf).join('\n').trim();
        if (!userText) {
          sendJson(res, 400, { error: { message: 'messages must include a user message', type: 'invalid_request_error' } });
          return;
        }
        const systemText = messages.filter((m) => m.role === 'system' || m.role === 'developer').map(textOf).filter(Boolean);
        const payload = await chatCompletion({
          session_id: body.session_id || body.user || 'openai-compat',
          model: body.model || 'mock',
          prompt: userText,
          priorSummary: systemText,
        });
        sendJson(res, 200, {
          id: 'chatcmpl-' + crypto.randomUUID(),
          object: 'chat.completion',
          created: Math.floor(Date.now() / 1000),
          model: payload.model,
          choices: [{ index: 0, message: { role: 'assistant', content: payload.reply }, finish_reason: 'stop' }],
          pneuma: { record: payload.record, pii: payload.pii, contextUsed: payload.contextUsed },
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
        sendJson(res, 200, leaderboard.report());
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

      if (url.pathname === '/api/providers/custom' && req.method === 'GET') {
        sendJson(res, 200, { providers: customProviders.list() });
        return;
      }

      if (url.pathname === '/api/providers/custom' && req.method === 'POST') {
        const raw = await readBody(req);
        const body = JSON.parse(raw || '{}');
        const created = await customProviders.add(body);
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
          available: p.apiKey !== undefined ? Boolean(p.apiKey) || isLocalUrl(p.baseUrl) : true,
          connected: p.kind === 'playwright' ? connections.isConnected(p.id) : undefined,
        }));
        sendJson(res, 200, data);
        return;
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
      const msg = err instanceof Error ? err.message : String(err);
      sendJson(res, 500, { error: escapeHtml(msg) });
    }
  });
}

export function startServer({ port = 0, captureBridgeUrl = process.env.PNEUMA_BRIDGE_URL, publicDir, cdpUrl = process.env.PNEUMA_CDP_URL, userDataDir = process.env.PNEUMA_USER_DATA_DIR, claudeApiKey = process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || null } = {}) {
  const captureClient = captureBridgeUrl ? new CaptureClient(captureBridgeUrl) : null;
  const recallClient = captureBridgeUrl ? new RecallClient(captureBridgeUrl) : null;
  const identityClient = captureBridgeUrl ? new IdentityClient(captureBridgeUrl) : null;
  const onboardingClient = captureBridgeUrl ? new OnboardingClient(captureBridgeUrl) : null;
  const providers = defaultProviders(cdpUrl, userDataDir, claudeApiKey);
  const keychain = new KeychainStore();
  const server = createServer({ providers, captureClient, recallClient, identityClient, onboardingClient, bridgeHealthUrl: captureBridgeUrl || null, keychain, publicDir,
    verifiedUse: process.env.PNEUMA_TRIAL_VERIFIED_USE === '1' });
  return (async () => {
    if (!claudeApiKey && keychain.available()) {
      const stored = await keychain.get('claude-api');
      if (stored) {
        const provider = providers.find((p) => p.id === 'claude-api');
        if (provider) provider.apiKey = stored;
      }
    }
    const customProviders = server && typeof server.customProviders !== 'undefined' ? server.customProviders : null;
    if (customProviders) await customProviders.hydrateKeys();
    return new Promise((resolve) => {
      server.listen(port, '127.0.0.1', () => {
        const addr = server.address();
        resolve({ server, url: `http://127.0.0.1:${addr.port}` });
      });
    });
  })();
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const port = Number(process.env.PORT || 0);
  const url = process.env.PNEUMA_BRIDGE_URL || '';
  const cdpUrl = process.env.PNEUMA_CDP_URL || null;
  const userDataDir = process.env.PNEUMA_USER_DATA_DIR || null;
  const claudeApiKey = process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || null;
  startServer({ port, captureBridgeUrl: url || null, cdpUrl, userDataDir, claudeApiKey })
    .then(({ url }) => {
      console.error(`chat server listening at ${url}`);
    })
    .catch((err) => {
      console.error('failed to start chat server:', err);
      process.exitCode = 1;
    });
}
