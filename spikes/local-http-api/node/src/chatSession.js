// The bridge owns the position, ordinal and sealed declarations. Never use
// text from an outgoing worker or caller-supplied history to rebuild them.
import { requestedSlot } from './interpretDeclaration.js';
import { parseCommand } from './memoryProjection.js';
import { subjectFocus } from './subjectFocus.js';
import { reconfirmation } from './reconfirmation.js';

export const localMemorySearch = prompt => /^find\s+memory\b/i.test(prompt.trim());

const present = s => typeof s === 'string' && s.trim().length > 0;
const writes = new Set(['remember', 'correct', 'withdraw', 'complete']);

// The broad proposal experiment cannot author a claim. Require an explicit
// instruction with one first-person predicate, a known slot and literal value.
function requestedDeclaration(prompt) {
  const match = /^(?:please )?remember that (.+)$/i.exec(prompt);
  if (!match) return null;
  const text = match[1];
  const p = requestedSlot(text);
  if (!p) return null;
  return parseCommand('remember ' + p.kind + ' ' + p.key + ' = ' + p.value);
}

class BootstrapRequired extends Error {}

export class ChatSession {
  constructor(baseUrl) {
    this.base = baseUrl.replace(/\/$/, '');
  }

  async post(path, body) {
    const response = await fetch(this.base + '/chat/' + path, {
      method: 'POST', redirect: 'error', headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (path === 'session' && response.status === 422 &&
        (await response.json()).error === 'capture: identity-bootstrap-required') throw new BootstrapRequired();
    if (!response.ok) throw new Error('Session change refused. Check the current record before retrying.');
    return response.json();
  }

  async read(sessionId, identityClient, prompt, receipt) {
    const query = prompt?.trim().replace(/^find\s+memory(?:\s+|$)/i, '').slice(0, 4096);
    // A possessive can be one token in the exact normaliser. Include the
    // original subject spelling for the first step of a local question.
    const seed = query && localMemorySearch(prompt) ? query.replace(/['’]s\b/gi, '') : query;
    const read = () => this.post('session', { session_id: sessionId, receipt, ...(seed ? { query: seed } : {}) });
    const s = await read().catch(async error => {
      if (!(error instanceof BootstrapRequired)) throw error;
      await identityClient.get();
      return read();
    });
    const identity = s.profile;
    const next = Number(s.next_turn?.slice(5));
    if (s.replay_version !== 'chat-session/2' ||
        ![identity?.name, identity?.instance_id, identity?.sponsor].every(present) || s.session_id !== sessionId ||
        !present(s.identity_id) || identity?.record_id !== s.identity_id || !present(s.read_position) ||
        !Number.isInteger(next) || next < 1 || next > 2048 || s.next_turn !== 'turn-' + next ||
        !Array.isArray(s.recent) || !Number.isSafeInteger(s.withheld_pairs) || s.withheld_pairs < 0 ||
        s.recent.length + s.withheld_pairs !== Math.min(next - 1, 6) ||
        !Array.isArray(s.anchors)) throw new Error('Unverified session');
    const ids = new Set();
    for (const row of s.recent) {
      if (![row.prompt, row.reply, row.prompt_id, row.reply_id].every(present)) throw new Error('Invalid pair');
      ids.add(row.prompt_id);
      ids.add(row.reply_id);
    }
    if (ids.size !== s.recent.length * 2) throw new Error('Duplicate source');
    for (const a of s.anchors) {
      if (a.support !== 'owner-declaration' ||
          ![a.record_id, a.source_id, a.kind, a.key, a.value].every(present)) throw new Error('Invalid declaration');
    }
    if (s.focus !== undefined) {
      for (const a of s.anchors) ids.add(a.record_id);
      if (!Array.isArray(s.focus) || new Set(s.focus).size !== s.focus.length ||
          s.focus.some(id => !ids.has(id))) throw new Error('Unverified selection');
    }
    return s;
  }

  async save(s, { model, prompt, reply, receipt }) {
    const result = await this.post('turn', {
      turn: { session_id: s.session_id, turn_id: s.next_turn, model, prompt, reply },
      read_position: s.read_position, receipt,
    });
    if (result.written !== 'new' || !result.prompt_id || !result.reply_id) throw new Error('Incomplete capture');
    return result;
  }

  // Reserved commands are served locally. They do not enter a model prompt,
  // the ordinary transcript, search, provider logs or the leaderboard.
  async command(s, prompt, compat) {
    if (localMemorySearch(prompt)) {
      if (compat || !Array.isArray(s.focus)) throw new Error('Local memory search requires a query');
      const byId = new Map(s.anchors.map(a => [a.record_id, a]));
      const question = prompt.trim().replace(/^find\s+memory\s+/i, '').replace(/\s+/g, ' ');
      const selection = subjectFocus(question, s.anchors, s.focus);
      // No fallback to neighbouring matches after a failed relationship
      // check. Plain keywords remain a navigation request.
      const asks = question.includes('?') ||
        /^(?:please )?(?:who|what|where|when|why|which|whose|how|do|does|did|can|could|is|are|was|were|would|should|tell|show|give)\b/i.test(question);
      const rows = selection?.rows ?? (asks ? []
        : s.focus.map(id => byId.get(id)).filter(Boolean).slice(0, 6));
      return { declaration: true, provider: 'local', providerLabel: 'Personal memory', model: 'local',
        contextUsed: rows.map(a => ({ kind: 'declaration', id: a.record_id, sourceId: a.source_id, text: a.value })),
        reply: rows.map(a => a.kind + ' ' + a.key + ' = ' + a.value).join('\n') ||
          'No matching current declaration in this conversation.' };
    }
    const cmd = parseCommand(prompt) ?? requestedDeclaration(prompt);
    if (!cmd) {
      if (/^(?:please\s+)?(?:remember:?\s+that\b|(?:remember|correct|withdraw|complete|recall|draft|summarise):?\s+(?:fact|preference|relationship|commitment|work|open)\b)/i.test(prompt)) {
        throw new Error('Invalid private command');
      }
      return null;
    }
    if (compat && writes.has(cmd.action)) throw new Error('Private writes require the local chat');
    const result = { declaration: true, provider: 'local', providerLabel: 'Personal memory', model: 'local', contextUsed: [] };
    if (writes.has(cmd.action)) {
      await this.post('anchor', { session_id: s.session_id, read_position: s.read_position,
        operation: cmd.action, kind: cmd.kind, key: cmd.key, value: cmd.value });
      return { ...result, declarationLabel: [cmd.action, cmd.kind, cmd.key].join(' '), reply: ({ remember: 'Saved.', correct: 'Corrected.', withdraw: 'Withdrawn.', complete: 'Completed.' })[cmd.action] };
    }
    if (cmd.action !== 'recall' && cmd.action !== 'open') throw new Error('Unsupported private command');
    const rows = s.anchors.filter(a => cmd.action === 'open'
      ? ['commitment', 'work'].includes(a.kind) : a.kind === cmd.kind && a.key === cmd.key);
    if (!compat && cmd.action === 'recall' && !rows.length) {
      const hint = reconfirmation(cmd.kind, cmd.key);
      if (hint) result.reconfirmation = hint;
    }
    result.contextUsed = rows.map(a => ({ kind: 'declaration', id: a.record_id, sourceId: a.source_id, text: a.value }));
    result.reply = rows.length ? rows.map(a => a.kind + ' ' + a.key + ' = ' + a.value).join('\n')
      : 'No current declaration in this conversation.';
    return result;
  }
}
