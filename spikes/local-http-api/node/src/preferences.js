// Saved candidate nominations. They carry no deployment or disclosure authority.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export function preferenceFile() {
  return process.env.PNEUMA_PREFERENCES_FILE || path.join(os.homedir(), '.pneumeral', 'preferences.json');
}

export function readPreferences(file = preferenceFile()) {
  try {
    const preferences = JSON.parse(fs.readFileSync(file, 'utf8'));
    return preferences && typeof preferences === 'object' && !Array.isArray(preferences) ? preferences : {};
  } catch {
    return {};
  }
}
