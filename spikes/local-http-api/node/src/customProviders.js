// User-registered OpenAI-compatible providers (E84-T01). Definitions live in
// a JSON file outside the repository; API keys go to platform key custody,
// never into this file. A library can be connected without a model id.

import fs from 'node:fs';
import { createHash, randomUUID } from 'node:crypto';
import { readPreferences } from './preferences.js';
import { ProviderRegistry, requiresRemotePolicy } from './providerRegistry.js';
import { writePrivate } from './privateFile.js';
import os from 'node:os';
import path from 'node:path';
import { OpenAiApiProvider, discover } from './providers/openaiApi.js';
import { RemoteApiProvider } from './providers/gateway.js';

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

function definitionIsRemote(def) {
  return requiresRemotePolicy({ baseUrl: def.base_url, remote: def.remote !== undefined && def.remote !== false });
}

function createAdapter(def, apiKey = '', forwarding = false) {
  const Adapter = forwarding || definitionIsRemote(def) ? RemoteApiProvider : OpenAiApiProvider;
  return new Adapter({ id: def.id, label: def.label, baseUrl: def.base_url, model: def.model, apiKey });
}

function slugify(label) {
  return label.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'provider';
}

export class CustomProviderStore {
  constructor({ file = process.env.PNEUMA_PROVIDERS_FILE || path.join(os.homedir(), '.pneumeral', 'providers.json'), keychain = null, fetchImpl = fetch } = {}) {
    this.fetchImpl = fetchImpl;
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
      // Older connections used a placeholder in the manual model slot.
      if (def.model === 'auto') {
        def.model = '';
        def.library = true;
      }
      this.providers.set(def.id, createAdapter(def));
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
      // A marked gateway binds a loopback address but forwards remotely.
      local: !definitionIsRemote(def) && !requiresRemotePolicy(this.providers.get(def.id))
        && isLocalUrl(def.base_url),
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
      const rows = Object.freeze(await discover(adapter, this.fetchImpl));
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
    const nominations = readPreferences();
    for (const def of this.definitions.filter(d => d.library)) {
      const adapter = this.providers.get(def.id);
      const rows = await this.refresh(def.id);
      const names = Array.isArray(nominations[def.id]) ? nominations[def.id] : [];
      const models = [];
      for (const row of rows) {
        if (row.inputRate === null || row.outputRate === null || !row.context) continue;
        try {
          const model = await evaluate({ providerId: def.id, baseUrl: def.base_url, ...row,
            nominated: names.includes(row.id) });
          if (model?.id !== row.id || model.cost?.currency !== 'USD'
              || model.cost.inputMicrosPerMillionTokens !== row.inputRate
              || model.cost.outputMicrosPerMillionTokens !== row.outputRate) continue;
          models.push(model);
        } catch { /* No independent evaluation for this revision. */ }
      }
      if (!models.length || adapter !== this.providers.get(def.id)) continue;
      const worker = createAdapter(def, adapter.apiKey, requiresRemotePolicy(adapter));
      worker.library = true;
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

  async add({ label, base_url, model, api_key = '', library = false, remote = false }) {
    label = String(label || '').trim();
    base_url = String(base_url || '').trim().replace(/\/$/, '');
    model = String(model || '').trim();
    if (!label || !base_url || model === 'auto' || (!model && library !== true) || (library && model)) {
      throw new Error('A label, endpoint and either library mode or a manual model are required');
    }
    if (remote !== true && remote !== false) {
      throw new Error('The remote flag is true or false');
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
    remote = definitionIsRemote({ base_url, remote });
    const definition = { id, label, base_url, model, ...(library && { library: true }), ...(remote && { remote: true }), has_key: Boolean(api_key) };
    if (api_key && this.keychain?.available()) {
      await this.keychain.set(id, api_key);
    }
    const provider = createAdapter(definition, api_key || '');
    this.definitions.push(definition);
    this.providers.set(id, provider);
    this._save();
    if (library) {
      const rows = await this.refresh(id);
      return { id, label, kind: 'library', library: true, count: rows.length,
        persistentKey: Boolean(api_key && this.keychain?.available()) };
    }
    return { id, label, kind: 'api', local: isLocalUrl(base_url) && !remote, available: Boolean(api_key) || isLocalUrl(base_url) };
  }

  remove(id) {
    this.definitions = this.definitions.filter((def) => def.id !== id);
    this.providers.delete(id);
    this.catalogs.delete(id);
    this._save();
  }
}
