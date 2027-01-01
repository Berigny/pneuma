// The bridge owns the position, ordinal and sealed declarations. Never use
// text from an outgoing worker or caller-supplied history to rebuild them.
import { parseCommand } from './memoryProjection.js';

const present = s => typeof s === 'string' && s.trim().length > 0;
const writes = new Set(['remember', 'correct', 'withdraw', 'complete']);

export class ChatSession {
  constructor(baseUrl) {
    this.base = baseUrl.replace(/\/$/, '');
  }

  async post(path, body) {
    const response = await fetch(this.base + '/chat/' + path, {
      method: 'POST', redirect: 'error', headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!response.ok) throw new Error('Session change refused. Check the current record before retrying.');
    return response.json();
  }

  async read(sessionId, identity) {
    const s = await this.post('session', { session_id: sessionId });
    const next = Number(s.next_turn?.slice(5));
    if (s.replay_version !== 'chat-session/1' || s.session_id !== sessionId ||
        !present(s.identity_id) || identity?.record_id !== s.identity_id || !present(s.read_position) ||
        !Number.isInteger(next) || next < 1 || next > 2048 || s.next_turn !== 'turn-' + next ||
        !Array.isArray(s.recent) || s.recent.length !== Math.min(next - 1, 6) ||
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
    const cmd = parseCommand(prompt);
    if (!cmd) {
      if (/^(remember|correct|withdraw|complete)\s+(fact|preference|relationship|commitment|work)\s/i.test(prompt)) {
        throw new Error('Invalid private command');
      }
      return null;
    }
    if (compat && writes.has(cmd.action)) throw new Error('Private writes require the local chat');
    if (compat) return null;
    const result = { declaration: true, provider: 'local', providerLabel: 'Personal memory', model: 'local', contextUsed: [] };
    if (writes.has(cmd.action)) {
      await this.post('anchor', { session_id: s.session_id, read_position: s.read_position,
        operation: cmd.action, kind: cmd.kind, key: cmd.key, value: cmd.value });
      return { ...result, reply: ({ remember: 'Saved.', correct: 'Corrected.', withdraw: 'Withdrawn.', complete: 'Completed.' })[cmd.action] };
    }
    if (cmd.action !== 'recall' && cmd.action !== 'open') return null;
    const rows = s.anchors.filter(a => cmd.action === 'open'
      ? ['commitment', 'work'].includes(a.kind) : a.kind === cmd.kind && a.key === cmd.key);
    result.contextUsed = rows.map(a => ({ kind: 'declaration', id: a.record_id, sourceId: a.source_id, text: a.value }));
    result.reply = rows.length ? rows.map(a => a.kind + ' ' + a.key + ' = ' + a.value).join('\n')
      : 'No current declaration in this conversation.';
    return result;
  }
}
