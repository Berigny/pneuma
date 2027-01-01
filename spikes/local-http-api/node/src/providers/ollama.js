// Ollama local HTTP API provider.

import { Provider } from '../provider.js';

export class OllamaProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'ollama', label: options.label || 'Ollama (local)', kind: 'api' });
    this.baseUrl = (options.baseUrl || process.env.OLLAMA_URL || 'http://localhost:11434').replace(/\/$/, '');
    this.model = options.model || process.env.OLLAMA_MODEL || 'lfm25-trial:latest';
  }

  async complete(sessionId, input) {
    const messages = [];
    if (typeof input === 'object' && (input.identity || input.posture || input.rules)) {
      const sys = [];
      if (input.identity) sys.push(input.identity);
      if (input.posture) sys.push(`Posture: ${input.posture}`);
      if (input.rules) {
        const rules = Array.isArray(input.rules) ? input.rules : [input.rules];
        sys.push(['Rules:', ...rules.map((r) => `- ${r}`)].join('\n'));
      }
      messages.push({ role: 'system', content: sys.join('\n\n') });
      messages.push({ role: 'user', content: this.promptText({ ...input, identity: undefined, posture: undefined, rules: undefined }) });
    } else {
      messages.push({ role: 'user', content: this.promptText(input) });
    }

    const body = {
      model: input?.modelName || this.model,
      messages,
      stream: false,
    };
    const res = await fetch(`${this.baseUrl}/v1/chat/completions`, {
      method: 'POST', redirect: 'error',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      const text = await res.text();
      // An explicit rejection is a certain outcome; callers may fail over.
      throw Object.assign(new Error(`Ollama API error (${res.status}): ${text.slice(0, 200)}`), { status: res.status });
    }
    const data = await res.json();
    const content = data.choices?.[0]?.message?.content || '';
    return {
      text: content.trim(),
      model: data.model || body.model,
      captureMethod: 'ollama-http',
      providerId: this.id,
    };
  }
}
