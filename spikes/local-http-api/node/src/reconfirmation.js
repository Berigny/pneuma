import { parseCommand } from './memoryProjection.js';

// Use only when an explicit local recall found no current row in a checked session.
export function reconfirmation(kind, key) {
  if ((kind !== 'fact' && kind !== 'preference') || typeof key !== 'string'
    || !parseCommand('recall ' + kind + ' ' + key)) return null;
  return 'No current ' + kind + ' for that key. For a new slot, use “remember ' + kind
    + ' <key> = <value>” with the same key and a value you supply now.';
}
