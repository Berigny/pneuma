// Scripted mock provider for tests and CI. Uses no network and no browser.

import fs from 'node:fs';
import { Provider } from '../provider.js';

export class MockProvider extends Provider {
  constructor({ responses = [], id = 'mock', label = 'Mock' } = {}) {
    super({ id, label, kind: 'mock' });
    this.responses = responses;
    this.calls = new Map();
  }

  static fromFile(path) {
    const data = JSON.parse(fs.readFileSync(path, 'utf8'));
    return new MockProvider({ responses: data.responses || [] });
  }

  async complete(sessionId, input) {
    const promptText = this.promptText(input);
    const key = `${sessionId}:${promptText}`;
    const count = (this.calls.get(key) || 0) + 1;
    this.calls.set(key, count);

    for (const entry of this.responses) {
      const modelMatches = !entry.model || !input?.model || entry.model === input.model;
      const contains = entry.promptContains || entry.prompt_contains || '';
      if (modelMatches && (!contains || promptText.toLowerCase().includes(contains.toLowerCase()))) {
        const failuresBeforeOk = entry.failuresBeforeOk ?? entry.failures_before_ok ?? 0;
        if (count <= failuresBeforeOk) {
          return { text: '', transient: true, providerId: this.id };
        }
        return {
          text: entry.text,
          model: entry.model || 'mock',
          captureMethod: 'mock',
          providerId: this.id,
        };
      }
    }

    return {
      text: `Mock reply to: ${promptText.slice(0, 80)}`,
      model: 'mock',
      captureMethod: 'mock',
      providerId: this.id,
    };
  }
}
