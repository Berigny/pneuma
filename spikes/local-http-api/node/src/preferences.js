// Preference sets for automatic model management (E84-T02). A small JSON
// file outside the repository maps a provider to an ordered candidate list.
// 'auto' resolves to the first candidate; the full AutoRouter can rank them
// by measured evidence as evaluations accumulate.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export function preferenceFile() {
  return process.env.PNEUMA_PREFERENCES_FILE || path.join(os.homedir(), '.pneumeral', 'preferences.json');
}

export function readPreferences(file = preferenceFile()) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch {
    return {};
  }
}

export function resolveAutoModel(providerId, model, file = preferenceFile()) {
  if (model && model !== 'auto') return model;
  const candidates = readPreferences(file)[providerId];
  if (Array.isArray(candidates) && candidates.length && candidates[0]) {
    return candidates[0];
  }
  throw new Error(`No model id or preference set for ${providerId}. Add a model id in Add provider, or a list in ${file}`);
}
