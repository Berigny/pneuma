// Ollama local HTTP API provider.

import { Provider } from '../provider.js';

export class OllamaProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'ollama', label: options.label || 'Ollama (local)', kind: 'api' });
    this.baseUrl = (options.baseUrl || process.env.OLLAMA_URL || 'http://localhost:11434').replace(/\/$/, '');
    this.model = options.model || process.env.OLLAMA_MODEL || 'lfm25-trial:latest';
  }

  async complete(sessionId, input) {
    const promptText = this.promptText(input);
    const body = {
      model: input?.modelName || this.model,
      messages: [{ role: 'user', content: promptText }],
      stream: false,
    };
    const res = await fetch(`${this.baseUrl}/v1/chat/completions`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`Ollama API error (${res.status}): ${text.slice(0, 200)}`);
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
