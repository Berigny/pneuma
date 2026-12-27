// Anthropic Messages API provider for Claude models.

import { Provider } from '../provider.js';
import { renderPrompt } from '../promptFormatter.js';

export class ClaudeApiProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'claude-api', label: options.label || 'Claude API', kind: 'api' });
    this.apiKey = options.apiKey || process.env.ANTHROPIC_API_KEY || process.env.PNEUMERAL || '';
    this.model = options.model || process.env.ANTHROPIC_MODEL || 'model-not-set';
    this.baseUrl = (options.baseUrl || 'https://api.anthropic.com').replace(/\/$/, '');
    this.maxTokens = options.maxTokens || 2048;
  }

  async complete(sessionId, input) {
    if (!this.apiKey) {
      throw new Error('Claude API key missing (set ANTHROPIC_API_KEY or PNEUMERAL)');
    }

    let system;
    let userContent;
    if (typeof input === 'object' && (input.identity || input.posture || input.rules)) {
      const parts = [];
      if (input.identity) parts.push(String(input.identity).trim());
      if (input.posture) parts.push(`Posture: ${String(input.posture).trim()}`);
      if (input.rules) {
        const rules = Array.isArray(input.rules) ? input.rules : [input.rules];
        parts.push(['Rules for this reply:', ...rules.map((r) => `- ${String(r).trim()}`)].join('\n'));
      }
      system = parts.join('\n\n');
      userContent = renderPrompt({
        ...input,
        identity: undefined,
        posture: undefined,
        rules: undefined,
      });
    } else {
      userContent = this.promptText(input);
    }

    const body = {
      model: input?.modelName || this.model,
      max_tokens: this.maxTokens,
      messages: [{ role: 'user', content: userContent }],
    };
    if (system) body.system = system;

    const res = await fetch(`${this.baseUrl}/v1/messages`, {
      method: 'POST',
      redirect: 'error',
      signal: AbortSignal.timeout(60000),
      headers: {
        'content-type': 'application/json',
        'anthropic-version': '2023-06-01',
        'x-api-key': this.apiKey,
      },
      body: JSON.stringify(body),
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
