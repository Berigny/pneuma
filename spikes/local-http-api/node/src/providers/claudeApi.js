// Anthropic Messages API provider for Claude models.

import { Provider } from '../provider.js';

export class ClaudeApiProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'claude-api', label: options.label || 'Claude API', kind: 'api' });
    this.apiKey = options.apiKey || process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || '';
    this.model = options.model || process.env.CLAUDE_MODEL || 'claude-sonnet-4-20250514';
    this.baseUrl = (options.baseUrl || 'https://api.anthropic.com').replace(/\/$/, '');
    this.maxTokens = options.maxTokens || 2048;
  }

  async complete(sessionId, input) {
    if (!this.apiKey) {
      throw new Error('Claude API key missing (set ANTHROPIC_API_KEY or PNEUMERAL)');
    }
    const promptText = this.promptText(input);
    const res = await fetch(`${this.baseUrl}/v1/messages`, {
      method: 'POST',
      redirect: 'error',
      signal: AbortSignal.timeout(60000),
      headers: {
        'content-type': 'application/json',
        'anthropic-version': '2023-06-01',
        'x-api-key': this.apiKey,
      },
      body: JSON.stringify({
        model: input?.modelName || this.model,
        max_tokens: this.maxTokens,
        messages: [{ role: 'user', content: promptText }],
      }),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`Claude API error (${res.status}): ${text.slice(0, 300)}`);
    }
    const data = await res.json();
    const parts = Array.isArray(data.content) ? data.content : [];
    const text = parts
      .filter((p) => p.type === 'text')
      .map((p) => p.text || '')
      .join('\n')
      .trim();
    if (!text) {
      throw new Error('Claude API returned empty text');
    }
    return {
      text,
      model: data.model || input?.modelName || this.model,
      captureMethod: 'anthropic-messages-api',
      providerId: this.id,
    };
  }
}
