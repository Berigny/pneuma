// Generic OpenAI-compatible HTTP API provider.

import { Provider } from '../provider.js';
import { resolveAutoModel } from '../preferences.js';

// The catalog is an inventory, never an admission. Unknown prices stay unknown.
function tokenRate(value) {
  if (typeof value !== 'string' || !/^\d{1,6}(?:\.\d{1,12})?$/.test(value)) return null;
  const [whole, fraction = ''] = value.split('.');
  const rate = Number(whole + fraction.padEnd(12, '0'));
  return Number.isSafeInteger(rate) ? rate : null;
}

export async function discover(provider) {
  const headers = { accept: 'application/json' };
  if (provider.apiKey) headers.authorization = 'Bearer ' + provider.apiKey;
  const response = await fetch(provider.baseUrl + '/models', {
    headers, redirect: 'error', signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) {
    await response.body?.cancel();
    throw new Error('Catalog unavailable');
  }
  let length = 0;
  const chunks = [];
  for await (const chunk of response.body) {
    length += chunk.byteLength;
    if (length > 4_000_000) throw new Error('Catalog too large');
    chunks.push(chunk);
  }
  const { data } = JSON.parse(Buffer.concat(chunks).toString('utf8'));
  if (!Array.isArray(data) || data.length > 4096) throw new Error('Invalid catalog');
  const seen = new Set();
  return data.map(row => {
    if (typeof row?.id !== 'string' || !/^[a-zA-Z0-9][a-zA-Z0-9._:/@-]{0,127}$/.test(row.id)
        || seen.has(row.id)) throw new Error('Ambiguous catalog');
    seen.add(row.id);
    return Object.freeze({ id: row.id,
      context: Number.isSafeInteger(row.context_length) && row.context_length > 0 ? row.context_length : null,
      inputRate: tokenRate(row.pricing?.prompt), outputRate: tokenRate(row.pricing?.completion) });
  });
}

export class OpenAiApiProvider extends Provider {
  constructor(options = {}) {
    super({ id: options.id || 'openai-api', label: options.label || 'OpenAI-compatible API', kind: 'api' });
    this.baseUrl = (options.baseUrl || process.env.OPENAI_API_BASE || 'http://localhost:11434/v1').replace(/\/$/, '');
    this.apiKey = options.apiKey ?? process.env.OPENAI_API_KEY ?? '';
    this.model = options.model || process.env.OPENAI_MODEL || 'lfm25-trial:latest';
  }

  async available(modelId, limits) {
    const row = (await discover(this)).find(model => model.id === modelId);
    if (!row) return false;
    // Library routes require fresh tariff and context agreement. Static
    // deployments may have a signed local tariff outside the catalog.
    if (this.library || limits.catalog || row.inputRate !== null || row.outputRate !== null) {
      if (row.inputRate !== limits.inputRate || row.outputRate !== limits.outputRate) return false;
    }
    return row.context === limits.context || (!this.library && !limits.catalog && row.context === null);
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
      signal: AbortSignal.timeout(this.descriptor?.models?.find(m => m.id === input?.modelName)?.latency?.timeoutMs ?? 90000),
      headers,
      body: JSON.stringify({
        model: resolveAutoModel(this.id, input?.modelName || this.model),
        messages,
        stream: false,
        ...(input?.maxTokens && { max_tokens: input.maxTokens }),
      }),
    });
    if (!res.ok) {
      await res.body?.cancel();
      throw new Error(`Provider unavailable (${res.status})`);
    }
    const data = await res.json();
    const content = data.choices?.[0]?.message?.content || '';
    return {
      text: content.trim(),
      model: data.model ?? (this.descriptor ? null : resolveAutoModel(this.id, input?.modelName || this.model)),
      usage: data.usage,
      captureMethod: 'openai-compatible-http',
      providerId: this.id,
    };
  }
}
