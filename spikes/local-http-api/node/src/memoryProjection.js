import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';

const COMMAND = /^(remember|correct|withdraw|recall|complete|draft|summarise) (fact|preference|relationship|work|commitment) ([a-z][a-z0-9-]{0,31})(?: = (.+))?$/u;
const UNSAFE_TEXT = /[\p{Cc}\p{Cs}\p{Zl}\p{Zp}]/u;
const VALUE_BYTES = 512;

export function parseCommand(text) {
  if (typeof text !== 'string' || UNSAFE_TEXT.test(text)) return null;
  if (text === 'recall open') return { action: 'open' };
  const match = COMMAND.exec(text);
  if (!match) return null;

  const [, action, kind, key, value] = match;
  const writesValue = action === 'remember' || action === 'correct';
  const work = kind === 'work' || kind === 'commitment';
  if ((action === 'complete' || action === 'draft') && !work) return null;
  if (action === 'summarise' && work) return null;
  if (writesValue) {
    if (!value || value.trim() !== value || Buffer.byteLength(value, 'utf8') > VALUE_BYTES) {
      return null;
    }
    return { action, kind, key, value };
  }
  return value === undefined ? { action, kind, key } : null;
}

// The caller supplies only human prompts from the verified vault snapshot.
// A bad row invalidates the entire projection.
export function projectMemory(turns) {
  if (!Array.isArray(turns)) throw invalidHistory();
  const state = new Map();
  replay(turns, 0, state, new Set());
  return activeEntries(state);
}

const SCOPE_FIELDS = ['replay_version', 'instance_id', 'identity_id', 'sponsor', 'session_id'];
const SNAPSHOT_FIELDS = new Set([...SCOPE_FIELDS, 'next_turn', 'read_position', 'turns']);

// Use a fresh projector for each trusted bridge and replay code version.
// A position is an opaque label. Reuse also requires the checked prompt prefix.
export function createProjector() {
  let cached;
  return function project(snapshot) {
    const previous = cached;
    cached = undefined;
    const { scope, position, turns } = readSnapshot(snapshot);
    if (position === undefined) return projectMemory(turns);

    let hash = createHash('sha256');
    let from = 0;
    let state = new Map();
    let sources = new Set();
    const sameScope = previous && scope.every((field, index) => field === previous.scope[index]);
    const samePosition = sameScope && position === previous.position;
    let reused = false;
    if (sameScope && turns.length >= previous.count && (!samePosition || turns.length === previous.count)) {
      for (let index = 0; index < previous.count; index++) {
        hashTurn(hash, readTurn(turns, index));
      }
      if (hash.copy().digest('hex') === previous.digest) {
        from = previous.count;
        ({ state, sources } = previous);
        reused = true;
      } else {
        hash = createHash('sha256');
      }
    }

    replay(turns, from, state, sources, hash);
    // A changed history under the same position is replayed without reuse.
    if (!samePosition || reused) {
      cached = { scope, position, count: turns.length, digest: hash.digest('hex'), state, sources };
    }
    return activeEntries(state).map(entry => ({ ...entry }));
  };
}

function readSnapshot(snapshot) {
  if (!snapshot || typeof snapshot !== 'object' || Array.isArray(snapshot)
      || Object.keys(snapshot).some(field => !SNAPSHOT_FIELDS.has(field))
      || !Object.hasOwn(snapshot, 'turns') || !Object.hasOwn(snapshot, 'next_turn')) {
    throw invalidHistory();
  }
  if (snapshot.replay_version !== 'controlled-session/1') throw invalidHistory();
  const { turns, next_turn } = snapshot;
  if (!Array.isArray(turns) || next_turn !== 'turn-' + (turns.length + 1)) {
    throw invalidHistory();
  }
  const scope = SCOPE_FIELDS.map(field => {
    if (!Object.hasOwn(snapshot, field)) throw invalidHistory();
    return snapshot[field];
  });
  if (!scope.every(singleLine)) throw invalidHistory();
  const position = Object.hasOwn(snapshot, 'read_position') ? snapshot.read_position : undefined;
  if (position !== undefined && !singleLine(position)) throw invalidHistory();
  return { scope, position, turns };
}

function singleLine(text) {
  return typeof text === 'string' && text !== '' && text.trim() === text && !UNSAFE_TEXT.test(text);
}

function readTurn(turns, index) {
  const turn = turns[index];
  if (!Object.hasOwn(turns, index) || !turn || typeof turn !== 'object'
      || Array.isArray(turn) || Object.keys(turn).length !== 3
      || !Object.hasOwn(turn, 'turn_id') || !Object.hasOwn(turn, 'prompt_id')
      || !Object.hasOwn(turn, 'prompt') || turn.turn_id !== 'turn-' + (index + 1)) {
    throw invalidHistory();
  }
  const { prompt_id: sourceId, prompt } = turn;
  if (typeof sourceId !== 'string' || typeof prompt !== 'string') throw invalidHistory();
  return { sourceId, prompt };
}

function hashTurn(hash, { sourceId, prompt }) {
  // The ordinal is checked by readTurn. JSON framing preserves both strings
  // exactly, including any separators they contain, without keeping old text.
  hash.update(JSON.stringify([sourceId, prompt]) + '\n');
}

function replay(turns, from, state, sources, hash) {
  for (let index = from; index < turns.length; index++) {
    const row = readTurn(turns, index);
    const { sourceId, prompt } = row;
    if (!sourceId || /\s/u.test(sourceId) || UNSAFE_TEXT.test(sourceId) || sources.has(sourceId)) {
      throw invalidHistory();
    }
    const command = parseCommand(prompt);
    if (!command) throw invalidHistory();
    sources.add(sourceId);
    if (hash) hashTurn(hash, row);

    const { action, kind, key, value } = command;
    const slot = kind + ':' + key;
    const prior = state.get(slot);
    switch (action) {
      case 'remember':
        if (prior === undefined) state.set(slot, { kind, key, value, sourceId });
        else if (typeof prior === 'object' && prior.value !== value) state.set(slot, 'conflict');
        break;
      case 'correct':
        if (prior !== undefined && prior !== 'absent' && prior !== 'completed') {
          state.set(slot, { kind, key, value, sourceId });
        }
        break;
      case 'withdraw':
        if (prior !== 'completed') state.set(slot, prior === undefined || prior === 'absent' ? 'absent' : 'withdrawn');
        break;
      case 'complete':
        state.set(slot, 'completed');
        break;
    }
  }
}

function activeEntries(state) {
  const entries = [];
  for (const entry of state.values()) {
    if (typeof entry === 'object') entries.push(entry);
  }
  return entries;
}

function invalidHistory() {
  return new TypeError('Invalid verified memory history');
}
