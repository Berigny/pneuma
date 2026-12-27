// Generic OpenAI-compatible HTTP API provider.

import { Provider } from '../provider.js';

export class OpenAiApiProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'openai-api', label: options.label || 'OpenAI-compatible API', kind: 'api' });
    this.baseUrl = (options.baseUrl || process.env.OPENAI_API_BASE || 'http://localhost:11434/v1').replace(/\/$/, '');
    this.apiKey = options.apiKey || process.env.OPENAI_API_KEY || '';
    this.model = options.model || process.env.OPENAI_MODEL || 'lfm25-trial:latest';
  }

  async complete(sessionId, input) {
    const promptText = this.promptText(input);
    const headers = { 'content-type': 'application/json' };
    if (this.apiKey) headers['authorization'] = `Bearer ${this.apiKey}`;
    const res = await fetch(`${this.baseUrl}/chat/completions`, {
      method: 'POST',
      headers,
      body: JSON.stringify({
        model: input?.modelName || this.model,
        messages: [{ role: 'user', content: promptText }],
        stream: false,
      }),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`API error (${res.status}): ${text.slice(0, 200)}`);
    }
    const data = await res.json();
    const content = data.choices?.[0]?.message?.content || '';
    return {
      text: content.trim(),
      model: data.model || this.model,
      captureMethod: 'openai-compatible-http',
      providerId: this.id,
    };
  }
}
