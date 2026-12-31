// Provider decorator that pseudonymises PII before external inference and
// rebuilds the reply locally (E84-T04). Core orchestration is unchanged.

import { Provider } from './provider.js';
import { PiiVault } from './pii.js';

export class RedactingProvider extends Provider {
  constructor(inner, { vault = new PiiVault(), enabled = true } = {}) {
    super({ id: inner.id, label: inner.label, kind: inner.kind });
    this.inner = inner;
    this.vault = vault;
    this.enabled = enabled;
  }

  get apiKey() {
    return this.inner.apiKey;
  }

  set apiKey(value) {
    this.inner.apiKey = value;
  }

  async complete(sessionId, input) {
    if (!this.enabled) return this.inner.complete(sessionId, input);
    const request = this.vault.forRequest();
    const { state, counts } = request.redactState(input);
    const result = await this.inner.complete(sessionId, state);
    const restored = request.restore(result.text);
    return {
      ...result,
      text: restored.text,
      pii: {
        redacted: counts,
        restored: restored.restored,
        unmatched: restored.unmatched.length,
      },
    };
  }
}
