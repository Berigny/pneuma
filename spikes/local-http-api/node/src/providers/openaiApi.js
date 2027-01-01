// Generic OpenAI-compatible HTTP API provider.

import { Provider } from '../provider.js';

// The catalog is an inventory, never an admission. Unknown prices stay unknown.
function tokenRate(value) {
  if (typeof value !== 'string' || !/^\d{1,6}(?:\.\d{1,12})?$/.test(value)) return null;
  const [whole, fraction = ''] = value.split('.');
  const rate = Number(whole + fraction.padEnd(12, '0'));
  return Number.isSafeInteger(rate) ? rate : null;
}

export async function discover(provider, fetchImpl = fetch) {
  const headers = { accept: 'application/json' };
  if (provider.apiKey) headers.authorization = 'Bearer ' + provider.apiKey;
  const response = await fetchImpl(provider.baseUrl + '/models', {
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
  const rows = [];
  for (const row of data) {
    // A catalog can carry alias shapes this app cannot address (prefixed
    // shortcuts, say). Those rows are unusable, never ambiguous: skip them.
    if (typeof row?.id !== 'string' || !/^[a-zA-Z0-9][a-zA-Z0-9._:/@-]{0,127}$/.test(row.id)) continue;
    if (seen.has(row.id)) throw new Error('Ambiguous catalog');
    seen.add(row.id);
    rows.push(Object.freeze({ id: row.id,
      context: Number.isSafeInteger(row.context_length) && row.context_length > 0 ? row.context_length : null,
      catalogPricing: Object.hasOwn(row, 'pricing'),
      inputRate: tokenRate(row.pricing?.prompt), outputRate: tokenRate(row.pricing?.completion) }));
  }
  return rows;
}

function isPlainObject(value) {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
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
    // Static loopback deployments can use a signed tariff when the catalog omits pricing.
    const loopback = ['localhost', '127.0.0.1', '[::1]'].includes(new URL(this.baseUrl).hostname);
    const staticLocal = loopback && !this.library && !limits.catalog;
    const knownRates = [limits.inputRate, limits.outputRate].every(rate => Number.isSafeInteger(rate) && rate >= 0);
    const ratesMatch = row.inputRate === limits.inputRate && row.outputRate === limits.outputRate;
    return knownRates && (ratesMatch || (staticLocal && !row.catalogPricing))
      && (row.context === limits.context || (staticLocal && row.context === null));
  }

  async complete(sessionId, input) {
    const model = input?.modelName ?? this.model;
    if (typeof model !== 'string' || !model || model !== model.trim() || model === 'auto') {
      throw new Error('Configure an explicit model for this provider');
    }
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
      signal: AbortSignal.timeout(this.descriptor?.models?.find(m => m.id === model)?.latency?.timeoutMs ?? 90000),
      headers,
      body: JSON.stringify({
        // Per-step request options (a suite's effort level, say). The
        // adapter's own fields always win.
        ...(isPlainObject(input?.providerOptions) ? input.providerOptions : {}),
        model,
        messages,
        stream: false,
        ...(input?.maxTokens && { max_tokens: input.maxTokens }),
      }),
    });
    if (!res.ok) {
      await res.body?.cancel();
      // An explicit rejection is a certain outcome; callers may fail over.
      throw Object.assign(new Error(`Provider unavailable (${res.status})`), { status: res.status });
    }
    const data = await res.json();
    const content = data.choices?.[0]?.message?.content || '';
    return {
      text: content.trim(),
      model: data.model ?? (this.descriptor ? null : model),
      usage: data.usage,
      captureMethod: 'openai-compatible-http',
      providerId: this.id,
    };
  }
}
