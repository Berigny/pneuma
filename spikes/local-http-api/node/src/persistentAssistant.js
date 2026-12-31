// E87. Dedicated synthetic sessions only. Workers have no capture, search or
// identity capability. The host supplies the session and source-specific grants.
import { randomUUID } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';
import { createProjector, parseCommand } from './memoryProjection.js';
import { selectWorkers } from './selectionClient.js';
import { releaseMemory } from './memoryRelease.js';
import { ProviderRegistry } from './providerRegistry.js';
import { PiiVault } from './pii.js';

const refused = (status, error) => ({ status, error });
const unavailable = () => refused(503, 'Verified memory unavailable');
const denied = () => refused(403, 'No authorised release');
const present = value => typeof value === 'string' && value.length > 0;
const matches = ({ kind, key }, entry) => entry.kind === kind && entry.key === key;

function currentPrompt(body, sessionId, compat) {
  const fields = compat ? ['messages', 'model', 'session_id', 'stream'] : ['prompt', 'model', 'session_id'];
  if (!body || typeof body !== 'object' || body.session_id !== sessionId || body.model !== 'auto'
      || Object.keys(body).some(k => !fields.includes(k))) return null;
  if (!compat) return body.prompt;
  if (body.stream !== undefined && body.stream !== false) return null;
  if (!Array.isArray(body.messages) || body.messages.length !== 1) return null;
  const message = body.messages[0];
  if (message?.role !== 'user' || Object.keys(message).length !== 2) return null;
  return message.content;
}

function localReply(command, entries) {
  const { action } = command;
  if (action !== 'open' && action !== 'recall') return 'Instruction recorded.';
  const selected = entries.filter(e => action === 'open'
    ? e.kind === 'work' || e.kind === 'commitment' : matches(command, e));
  return selected.map(e => e.kind + ' ' + e.key + ' = ' + JSON.stringify(e.value)
    + ' [record://' + e.sourceId + ']').join('\n') || 'No current verified entry.';
}

// The selector can suggest several candidates. A grant binds a single source,
// signed identity version and worker revision. No fallback after disclosure.
async function choose({ select, grants, registry, router }, snapshot, entries, command) {
  if (!(registry instanceof ProviderRegistry) || !Array.isArray(grants)) return null;
  const task = command.action;
  const entry = entries.find(e => matches(command, e));
  if (!entry) return null;
  const scoped = grants.filter(g => g.identityId === snapshot.identity_id
    && g.sourceId === entry.sourceId && g.rule?.task === task && matches(command, g.rule));
  if (scoped.length === 0) return null;
  const candidates = router
    ? await router.rank(task, { localOnly: ['preference', 'relationship', 'commitment'].includes(command.kind) })
    : await selectWorkers(select, task);
  for (const candidate of candidates) {
    const { providerId, modelId } = candidate;
    const allowed = scoped.filter(g => g.rule.providerId === providerId && g.rule.modelId === modelId);
    if (allowed.length !== 1) continue;
    const { descriptorDigest, rule } = allowed[0];
    let release;
    try {
      release = releaseMemory({ task, kind: command.kind, key: command.key,
        entries, providerId, modelId, policy: [rule] });
    } catch {
      continue;
    }
    if (release.sourceId !== entry.sourceId) return null;
    const worker = router ? candidate.worker : await registry.resolve(providerId, modelId);
    const a = worker.admission;
    if (!a || a.instanceId !== snapshot.instance_id || a.sponsorId !== snapshot.sponsor
        || a.providerId !== providerId || a.modelId !== modelId || worker.id !== providerId
        || worker.modelId !== modelId || !present(descriptorDigest)
        || descriptorDigest !== a.descriptorDigest) return null;
    if (rule.zone === 'local' && !worker.local) return null;
    if (!router && !worker.local && worker.kind !== 'mock') continue;
    if (router && !await router.available(candidate)) continue;
    return { worker, release, descriptorDigest, rule: { ...rule }, candidate };
  }
  return null;
}

export function createPersistentAssistant({ bridgeUrl, sessionId, select, grants = [] }, registry, router, piiVault = new PiiVault({ dir: null })) {
  const url = new URL(bridgeUrl);
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' || !url.port
      || url.href !== url.origin + '/' || !present(sessionId) || !/^[a-z0-9-]{1,64}$/.test(sessionId)) {
    throw new TypeError('Expected one local trial bridge and a dedicated session');
  }

  async function bridge(path, body) {
    const response = await fetch(url.origin + path, {
      redirect: 'error', signal: AbortSignal.timeout(15000),
      ...(body && { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }),
    });
    if (!response.ok) throw new Error('Bridge refused');
    return response.json();
  }

  const project = createProjector();
  let pinned;
  async function read() {
    // Only bootstrap can create the initial identity. Every continuing read
    // derives identity, prompt history and next turn from one actor snapshot.
    const id = pinned ? null : await bridge('/identity');
    const snapshot = await bridge('/trial/session', { session_id: sessionId });
    if (snapshot.session_id !== sessionId || !present(snapshot.instance_id) || !present(snapshot.sponsor)
        || !present(snapshot.identity_id) || !present(snapshot.read_position)
        || (!pinned && (!id || id.instance_id !== snapshot.instance_id
          || id.record_id !== snapshot.identity_id || id.sponsor !== snapshot.sponsor))
        || !Array.isArray(snapshot.turns) || snapshot.next_turn !== 'turn-' + (snapshot.turns.length + 1)
        || snapshot.turns.length >= 2047) throw new Error('Unexpected snapshot');
    pinned ??= { sponsor: snapshot.sponsor, instance: snapshot.instance_id };
    if (pinned.sponsor !== snapshot.sponsor || pinned.instance !== snapshot.instance_id) throw new Error('Changed vault');
    return snapshot;
  }

  async function turn(prompt, command) {
    const snapshot = await read();
    const entries = project(snapshot);
    let reply = localReply(command, entries);
    let provider = 'local';
    let model = 'local';
    let attribution = 'direct';
    let pii = null;
    let advisory = false;
    if (command.action === 'draft' || command.action === 'summarise') {
      const selected = await choose({ select, grants, registry, router }, snapshot, entries, command);
      if (!selected) return denied();
      const { worker, release, descriptorDigest, rule } = selected;
      const privacy = piiVault.forRequest();
      const request = privacy.tokenize(release.userPrompt);
      if (Buffer.byteLength(request.text) > rule.maxBytes) return denied();
      // Host configuration can change while the selector and registry run.
      // Check the grant again after the registry's final baseline check.
      const stillCurrent = async () => {
        if (!isDeepStrictEqual(snapshot, await read())) return false;
        const matching = grants.filter(g => g.sourceId === release.sourceId && g.identityId === snapshot.identity_id
          && g.rule?.providerId === worker.id && g.rule.modelId === worker.modelId
          && g.rule.task === command.action && matches(command, g.rule));
        return matching.length === 1 && matching[0].descriptorDigest === descriptorDigest
          && isDeepStrictEqual(matching[0].rule, rule);
      };
      const guard = async () => {
        if (!await stillCurrent()) throw new Error('Stale release');
      };
      const result = router
        ? await router.complete(selected.candidate, { userPrompt: request.text }, guard)
        : await worker.complete(randomUUID(), { userPrompt: request.text }, guard);
      if (!present(result.text) || Buffer.byteLength(result.text) > 8192 || !await stillCurrent()) return unavailable();
      const restored = privacy.restore(result.text);
      if (Buffer.byteLength(restored.text) > 8192) return unavailable();
      provider = worker.id;
      model = worker.modelId;
      attribution = JSON.stringify([provider, model, descriptorDigest, release.sourceId]);
      pii = { redacted: request.counts, restored: restored.restored, unmatched: restored.unmatched.length };
      advisory = true;
      reply = 'Advisory draft from [record://' + release.sourceId + ']\n' + restored.text;
    }
    // Keep the original human source in one place. A read or generated
    // suggestion must never create a second lasting copy of its value.
    const record = await bridge('/trial/session/turn', {
      identity_id: snapshot.identity_id, read_position: snapshot.read_position,
      turn: { session_id: sessionId, turn_id: snapshot.next_turn, prompt, model: attribution,
        reply: advisory ? 'Advisory response delivered.' : 'Local instruction processed.' },
    });
    if (record.written !== 'new' || !present(record.prompt_id) || !present(record.reply_id)) return unavailable();
    return { status: 200, payload: { reply, provider, model, advisory, record, pii, contextUsed: [] } };
  }

  // Serialize both interfaces together. Failed work must release the queue.
  let tail = Promise.resolve();
  return async (body, compat) => {
    const prompt = currentPrompt(body, sessionId, compat);
    const command = parseCommand(prompt);
    if (!command) return refused(400, 'Expected a supported command for this trial session');
    const next = tail.then(() => turn(prompt, command)).catch(unavailable);
    tail = next.then(() => undefined);
    return next;
  };
}
