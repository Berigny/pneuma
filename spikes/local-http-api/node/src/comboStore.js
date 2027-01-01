// Named combos live outside the repository, next to the provider store.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { validateComboSteps } from './providers/combo.js';
import { writePrivate } from './privateFile.js';

export function comboFile() {
  return process.env.PNEUMA_COMBOS_FILE || path.join(os.homedir(), '.pneumeral', 'combos.json');
}

export function readCombos(file = comboFile()) {
  let raw;
  try {
    raw = JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch {
    return [];
  }
  if (!Array.isArray(raw)) return [];
  const combos = [];
  for (const entry of raw) {
    try {
      const id = String(entry?.id ?? '').trim();
      const label = String(entry?.label ?? '').trim();
      if (!id || !label) continue;
      combos.push({ id, label, steps: validateComboSteps(entry?.steps) });
    } catch {
      // A malformed entry supplies no combo.
    }
  }
  return combos;
}

export function saveCombo({ label, steps }, file = comboFile()) {
  label = String(label || '').trim();
  if (!label) throw new Error('Name the combo');
  const checked = validateComboSteps(steps);
  const combos = readCombos(file);
  const base = label.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'combo';
  let id = base;
  let n = 1;
  while (combos.some(combo => combo.id === id)) {
    n += 1;
    id = `${base}-${n}`;
  }
  const definition = { id, label, steps: checked.map(step => ({ ...step })) };
  combos.push(definition);
  fs.mkdirSync(path.dirname(file), { recursive: true, mode: 0o700 });
  writePrivate(file, JSON.stringify(combos, null, 2));
  return definition;
}
