// Define a named combo for the chat UI from provider:model steps, for
// example a suite's tiers from low to high or several providers pooled
// behind one alias:
//
//   node combo-connect.mjs "Free auto" local-gateway:free-auto ollama:tier-low ollama:tier-high
//
// The definition is written to the combo store outside the repository
// (PNEUMA_COMBOS_FILE overrides it) and loaded when the chat server starts.
// Per-step request options, such as a suite's effort level, are edited in
// that file directly.

import { fileURLToPath } from 'node:url';

import { saveCombo } from './src/comboStore.js';

export function parseSteps(args) {
  return args.map((arg) => {
    const split = String(arg).indexOf(':');
    if (split < 1 || split === arg.length - 1) {
      throw new Error(`Step "${arg}" is not provider:model`);
    }
    return { providerId: arg.slice(0, split), modelId: arg.slice(split + 1) };
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [label, ...stepArgs] = process.argv.slice(2);
  try {
    if (!label || stepArgs.length === 0) {
      throw new Error('Usage: node combo-connect.mjs "Label" provider:model [provider:model ...]');
    }
    const def = saveCombo({ label, steps: parseSteps(stepArgs) });
    console.error(`combo "${def.label}" saved as ${def.id} with ${def.steps.length} step(s); `
      + 'restart the chat server to load it');
  } catch (err) {
    console.error(`combo setup failed: ${err.message}`);
    process.exitCode = 1;
  }
}
