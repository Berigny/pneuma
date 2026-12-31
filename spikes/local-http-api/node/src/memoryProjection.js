import { Buffer } from 'node:buffer';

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
  const sources = new Set();
  for (let index = 0; index < turns.length; index++) {
    const turn = turns[index];
    if (!Object.hasOwn(turns, index) || !turn || typeof turn !== 'object'
        || Array.isArray(turn) || Object.keys(turn).length !== 3
        || !Object.hasOwn(turn, 'turn_id') || !Object.hasOwn(turn, 'prompt_id')
        || !Object.hasOwn(turn, 'prompt') || turn.turn_id !== 'turn-' + (index + 1)) {
      throw invalidHistory();
    }
    const sourceId = turn.prompt_id;
    if (typeof sourceId !== 'string' || !sourceId || /\s/u.test(sourceId)
        || UNSAFE_TEXT.test(sourceId) || sources.has(sourceId)) {
      throw invalidHistory();
    }
    sources.add(sourceId);

    const command = parseCommand(turn.prompt);
    if (!command) throw invalidHistory();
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
  return [...state.values()].filter((entry) => typeof entry === 'object');
}

function invalidHistory() {
  return new TypeError('Invalid verified memory history');
}
