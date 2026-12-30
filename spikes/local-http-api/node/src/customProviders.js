// User-registered OpenAI-compatible providers (E84-T01). Definitions live in
// a JSON file outside the repository; API keys go to platform key custody,
// never into this file. Model ids are supplied by the person, never hardcoded.

import fs from 'node:fs';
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

function slugify(label) {
  return label.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'provider';
}

export class CustomProviderStore {
  constructor({ file = process.env.PNEUMA_PROVIDERS_FILE || path.join(os.homedir(), '.pneumeral', 'providers.json'), keychain = null } = {}) {
    this.file = file;
    this.keychain = keychain;
    this.definitions = [];
    this.providers = new Map();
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

  async add({ label, base_url, model, api_key = '' }) {
    label = String(label || '').trim();
    base_url = String(base_url || '').trim().replace(/\/$/, '');
    model = String(model || '').trim();
    if (!label || !base_url || !model) {
      throw new Error('label, base_url and model are required');
    }
    if (!/^https?:\/\//.test(base_url)) {
      throw new Error('base_url must be an http(s) URL');
    }
    let id = slugify(label);
    let n = 1;
    while (this.providers.has(id)) {
      n += 1;
      id = `${slugify(label)}-${n}`;
    }
    const definition = { id, label, base_url, model, has_key: Boolean(api_key) };
    if (api_key && this.keychain?.available()) {
      await this.keychain.set(id, api_key);
    }
    const provider = new OpenAiApiProvider({ id, label, baseUrl: base_url, model, apiKey: api_key || '' });
    this.definitions.push(definition);
    this.providers.set(id, provider);
    this._save();
    return { id, label, kind: 'api', local: isLocalUrl(base_url), available: Boolean(api_key) || isLocalUrl(base_url) };
  }

  remove(id) {
    this.definitions = this.definitions.filter((def) => def.id !== id);
    this.providers.delete(id);
    this._save();
  }
}
