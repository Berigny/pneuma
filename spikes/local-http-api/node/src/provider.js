// Base Provider class and retry wrapper for the chat bridge.

import { renderPrompt, runChecks } from './promptFormatter.js';

export class Provider {
  constructor({ id, label, kind, descriptor = null }) {
    this.id = id;
    this.label = label;
    this.kind = kind;
    this.descriptor = descriptor;
  }

  // Registered adapters describe their configured deployment and models.
  describe() {
    if (this.descriptor === null) return null;
    return { ...this.descriptor, id: this.id, label: this.label, kind: this.kind };
  }

  async complete(_sessionId, _input) {
    throw new Error(`${this.constructor.name}.complete() not implemented`);
  }

  // Turn canonical state (or a plain string) into the text sent to a web UI.
  promptText(input) {
    if (typeof input === 'string') {
      return renderPrompt({ userPrompt: input });
    }
    return renderPrompt(input);
  }
}

export { renderPrompt, runChecks };
export { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from './providerRegistry.js';

// Run a provider with deterministic checks and bounded itemised retries.
// Each retry uses a fresh thread (1 reply per thread) and appends the retry
// suffix inside the same prompt shape.
export async function completeWithRetry(provider, sessionId, input, options = {}) {
  const { checks = {}, maxAttempts = 3, baseDelayMs = 500 } = options;
  const state = typeof input === 'string' ? { userPrompt: input } : { ...input };
  let best = null;
  let bestFailures = Number.POSITIVE_INFINITY;

  for (let attempt = 1; attempt <= maxAttempts; attempt++) {
    const result = await provider.complete(sessionId, state);
    const text = result.text || '';
    const { pass, failures } = runChecks(text, checks);

    if (pass) {
      return { ...result, attempt, strategy: attempt === 1 ? 'single' : 'retry', checkFailures: [] };
    }

    if (failures.length < bestFailures) {
      bestFailures = failures.length;
      best = { ...result, attempt, strategy: 'best-so-far', checkFailures: failures };
    }

    if (attempt < maxAttempts) {
      const delay = baseDelayMs * Math.pow(2, attempt - 1);
      await new Promise((resolve) => setTimeout(resolve, Math.min(delay, 8000)));
      state.retryFeedback = {
        draft: text,
        issues: failures,
        failedChecks: failures.length,
      };
    }
  }

  if (best) return best;
  throw new Error('all attempts failed');
}
