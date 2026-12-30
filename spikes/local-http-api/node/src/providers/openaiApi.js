// Generic OpenAI-compatible HTTP API provider.

import { Provider } from '../provider.js';

export class OpenAiApiProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'openai-api', label: options.label || 'OpenAI-compatible API', kind: 'api' });
    this.baseUrl = (options.baseUrl || process.env.OPENAI_API_BASE || 'http://localhost:11434/v1').replace(/\/$/, '');
    this.apiKey = options.apiKey ?? process.env.OPENAI_API_KEY ?? '';
    this.model = options.model || process.env.OPENAI_MODEL || 'lfm25-trial:latest';
  }

  async complete(sessionId, input) {
    const headers = { 'content-type': 'application/json' };
    if (this.apiKey) headers['authorization'] = `Bearer ${this.apiKey}`;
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

    const res = await fetch(`${this.baseUrl}/chat/completions`, {
      method: 'POST', redirect: 'error',
      headers,
      body: JSON.stringify({
        model: input?.modelName || this.model,
        messages,
        stream: false,
        ...(input?.maxTokens && { max_tokens: input.maxTokens }),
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
      model: data.model || input?.modelName || this.model,
      usage: data.usage,
      captureMethod: 'openai-compatible-http',
      providerId: this.id,
    };
  }
}
