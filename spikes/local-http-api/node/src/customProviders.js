// User-registered OpenAI-compatible providers (E84-T01). Definitions live in
// a JSON file outside the repository; API keys go to platform key custody,
// never into this file. A library can be connected without a model id.

import fs from 'node:fs';
import { createHash, randomUUID } from 'node:crypto';
import { ProviderRegistry } from './providerRegistry.js';
import { writePrivate } from './privateFile.js';
import os from 'node:os';
import path from 'node:path';
import { OpenAiApiProvider } from './providers/openaiApi.js';

export function isLocalUrl(url) {
  if (!url) return false;
  try {
    const parsed = new URL(url);
    return ['http:', 'https:'].includes(parsed.protocol)
      && !parsed.username && !parsed.password
      && ['localhost', '127.0.0.1', '[::1]'].includes(parsed.hostname);
  } catch {
    return false;
  }
}

// The catalog is an inventory, never an admission. Unknown prices stay unknown.
function tokenRate(value) {
  if (typeof value !== 'string' || !/^\d{1,6}(?:\.\d{1,12})?$/.test(value)) return null;
  const [whole, fraction = ''] = value.split('.');
  const rate = Number(whole + fraction.padEnd(12, '0'));
  return Number.isSafeInteger(rate) ? rate : null;
}

async function discover(provider) {
  const headers = { accept: 'application/json' };
  if (provider.apiKey) headers.authorization = 'Bearer ' + provider.apiKey;
  const response = await fetch(provider.baseUrl + '/models', {
    headers, redirect: 'error', signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) throw new Error('Catalog unavailable');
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

function slugify(label) {
  return label.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'provider';
}

export class CustomProviderStore {
  constructor({ file = process.env.PNEUMA_PROVIDERS_FILE || path.join(os.homedir(), '.pneumeral', 'providers.json'), keychain = null } = {}) {
    this.file = file;
    this.keychain = keychain;
    this.definitions = [];
    this.providers = new Map();
    this.catalogs = new Map();
    this._load();
  }

  _load() {
    try {
      this.definitions = JSON.parse(fs.readFileSync(this.file, 'utf8'));
    } catch {
      this.definitions = [];
    }
    for (const def of this.definitions) {
      this.providers.set(def.id, new OpenAiApiProvider({
        id: def.id,
        label: def.label,
        baseUrl: def.base_url,
        model: def.model,
        apiKey: '',
      }));
    }
  }

  _save() {
    fs.mkdirSync(path.dirname(this.file), { recursive: true, mode: 0o700 });
    writePrivate(this.file, JSON.stringify(this.definitions, null, 2));
  }

  list() {
    return this.definitions.map((def) => ({
      id: def.id,
      label: def.label,
      base_url: def.base_url,
      model: def.model,
      local: isLocalUrl(def.base_url),
      ...(def.library && { library: true, count: this.catalogs.get(def.id)?.rows.length ?? 0 }),
      has_key: Boolean(def.has_key) || Boolean(this.providers.get(def.id)?.apiKey),
    }));
  }

  provider(id) {
    return this.providers.get(id);
  }

  async hydrateKeys() {
    if (!this.keychain?.available()) return;
    for (const def of this.definitions) {
      if (!def.has_key) continue;
      const key = await this.keychain.get(def.id);
      if (key) this.providers.get(def.id).apiKey = key;
    }
  }

  async refresh(id, force = false) {
    const adapter = this.providers.get(id);
    if (!adapter || !this.definitions.some(d => d.id === id && d.library)) return [];
    const cached = this.catalogs.get(id);
    if (!force && cached && Date.now() - cached.at < 15 * 60_000) return cached.rows;
    this.catalogs.delete(id);
    try {
      const rows = Object.freeze(await discover(adapter));
      if (this.providers.get(id) !== adapter) return [];
      this.catalogs.set(id, { at: Date.now(), rows });
      return rows;
    } catch {
      return [];
    }
  }

  // A trusted evaluator may return a tested descriptor. Its immutable revision,
  // provider endpoint, prices and capabilities still have to match the signed
  // admission. The evaluator receives neither credentials nor conversation data.
  async registry({ evaluate, ...trust }) {
    const providers = [];
    for (const def of this.definitions.filter(d => d.library)) {
      const adapter = this.providers.get(def.id);
      const rows = await this.refresh(def.id);
      const models = [];
      for (const row of rows) {
        if (row.inputRate === null || row.outputRate === null || !row.context) continue;
        try {
          const model = await evaluate({ providerId: def.id, baseUrl: def.base_url, ...row });
          if (model?.id !== row.id || model.cost?.currency !== 'USD'
              || model.cost.inputMicrosPerMillionTokens !== row.inputRate
              || model.cost.outputMicrosPerMillionTokens !== row.outputRate) continue;
          models.push(model);
        } catch { /* No independent evaluation for this revision. */ }
      }
      if (!models.length || adapter !== this.providers.get(def.id)) continue;
      const worker = new OpenAiApiProvider({ id: def.id, label: def.label,
        apiKey: adapter.apiKey, baseUrl: def.base_url });
      worker.descriptor = { revision: createHash('sha256').update(def.base_url).digest('hex'),
        capabilities: ['text'], cost: null, latency: { timeoutMs: 30000 }, models };
      providers.push(worker);
    }
    return new ProviderRegistry({ ...trust, providers });
  }

  current({ providerId, modelId, inputRate, outputRate, context }) {
    const cached = this.catalogs.get(providerId);
    return !!cached && Date.now() - cached.at < 15 * 60_000 && cached.rows.some(row =>
      row.id === modelId && row.inputRate === inputRate && row.outputRate === outputRate && row.context === context);
  }

  async add({ label, base_url, model, api_key = '', library = false }) {
    label = String(label || '').trim();
    base_url = String(base_url || '').trim().replace(/\/$/, '');
    model = String(model || '').trim();
    if (!label || !base_url || (!model && library !== true) || (library && model)) {
      throw new Error('A label, endpoint and either library mode or a manual model are required');
    }
    const url = new URL(base_url);
    if (url.username || url.password || url.search || url.hash ||
        (url.protocol !== 'https:' && !isLocalUrl(base_url))) {
      throw new Error('Use HTTPS or a local endpoint without credentials in the address');
    }
    let id = library ? 'library-' + randomUUID() : slugify(label);
    if (id === 'auto') throw new Error('Reserved provider id');
    let n = 1;
    while (this.providers.has(id)) {
      n += 1;
      id = `${slugify(label)}-${n}`;
    }
    const definition = { id, label, base_url, model, ...(library && { library: true }), has_key: Boolean(api_key) };
    if (api_key && this.keychain?.available()) {
      await this.keychain.set(id, api_key);
    }
    const provider = new OpenAiApiProvider({ id, label, baseUrl: base_url, model, apiKey: api_key || '' });
    this.definitions.push(definition);
    this.providers.set(id, provider);
    this._save();
    if (library) {
      const rows = await this.refresh(id);
      return { id, label, kind: 'library', library: true, count: rows.length,
        persistentKey: Boolean(api_key && this.keychain?.available()) };
    }
    return { id, label, kind: 'api', local: isLocalUrl(base_url), available: Boolean(api_key) || isLocalUrl(base_url) };
  }

  remove(id) {
    this.definitions = this.definitions.filter((def) => def.id !== id);
    this.providers.delete(id);
    this.catalogs.delete(id);
    this._save();
  }
}
