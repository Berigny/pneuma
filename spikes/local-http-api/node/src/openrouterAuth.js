// OpenRouter OAuth PKCE connection (E84-T01). One click opens the provider's
// authorization page in the person's browser; a loopback callback receives
// the code, and the exchanged user-controlled key goes to platform custody.
// No client registration is required by the provider's PKCE flow.

import crypto from 'node:crypto';
import http from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { preferenceFile } from './preferences.js';
import { discover } from './providers/openaiApi.js';

function openExternal(url) {
  const platform = process.platform;
  if (platform === 'darwin') return spawn('open', [url], { stdio: 'ignore' });
  if (platform === 'win32') return spawn('cmd', ['/c', 'start', '', url], { stdio: 'ignore' });
  return spawn('xdg-open', [url], { stdio: 'ignore' });
}

export class OpenRouterAuth {
  constructor({ keychain, customProviders, fetchImpl = fetch, openExternal: open = openExternal, callbackTimeoutMs = 180000 } = {}) {
    this.keychain = keychain;
    this.customProviders = customProviders;
    this.fetchImpl = fetchImpl;
    this.openExternal = open;
    this.callbackTimeoutMs = callbackTimeoutMs;
  }

  async connect({ model = 'auto' } = {}) {
    const verifier = crypto.randomBytes(32).toString('base64url');
    const challenge = crypto.createHash('sha256').update(verifier).digest('base64url');

    const { code, close } = await new Promise((resolve, reject) => {
      const server = http.createServer((req, res) => {
        const url = new URL(req.url, 'http://127.0.0.1');
        if (url.pathname !== '/callback') {
          res.writeHead(404).end();
          return;
        }
        const code = url.searchParams.get('code');
        const providerError = url.searchParams.get('error_description') || url.searchParams.get('error');
        if (providerError) {
          res.writeHead(400, { 'content-type': 'text/plain; charset=utf-8' });
          res.end('OpenRouter authorization failed: ' + providerError);
          server.close(() => reject(new Error('OpenRouter authorization failed: ' + providerError)));
          return;
        }
        res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
        res.end('<!doctype html><title>OpenRouter connected</title><p>OpenRouter is connected. You can close this tab and return to Pneumeral.</p>');
        server.close(() => resolve({ code, close: () => {} }));
      });
      const timer = setTimeout(() => {
        server.close(() => reject(new Error('OpenRouter approval timed out')));
      }, this.callbackTimeoutMs);
      server.listen(0, '127.0.0.1', () => {
        const callbackUrl = `http://127.0.0.1:${server.address().port}/callback`;
        const authUrl = 'https://openrouter.ai/auth?callback_url=' + encodeURIComponent(callbackUrl)
          + '&code_challenge=' + challenge + '&code_challenge_method=S256';
        this.openExternal(authUrl);
      });
      server.on('error', reject);
      server.on('close', () => clearTimeout(timer));
    });

    if (!code) throw new Error('OpenRouter did not return an authorization code');
    const res = await this.fetchImpl('https://openrouter.ai/api/v1/auth/keys', {
      method: 'POST', redirect: 'error',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ code, code_verifier: verifier, code_challenge_method: 'S256' }),
      signal: AbortSignal.timeout(60000),
    });
    const text = await res.text();
    let data;
    try {
      data = JSON.parse(text);
    } catch {
      data = {};
    }
    if (!res.ok || typeof data.key !== 'string' || !data.key.trim()) {
      throw new Error(`Provider connection failed (${res.status})`);
    }

    const created = await this.customProviders.add({
      label: 'OpenRouter',
      base_url: 'https://openrouter.ai/api/v1',
      ...(model === 'auto' ? { library: true } : { model }),
      api_key: data.key,
    });
    const preferencesSeeded = created.library
      ? await this.seedPreferences(data.key, created.id, this.customProviders.catalogs.get(created.id)?.rows ?? [])
      : await this.seedPreferences(data.key, created.id);
    return { ...created, connected: true, preferencesSeeded };
  }

  async seedPreferences(apiKey, id = 'openrouter', catalog) {
    const file = preferenceFile();
    if (existsSync(file)) return 0;
    try {
      const rows = catalog ?? await discover({ baseUrl: 'https://openrouter.ai/api/v1', apiKey }, this.fetchImpl);
      const freeIds = rows
        .filter((m) => m.id !== 'auto' && m.inputRate === 0 && m.outputRate === 0)
        .map((m) => m.id)
        .sort()
        .slice(0, 8);
      if (!freeIds.length) return 0;
      mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
      writeFileSync(file, JSON.stringify({ [id]: freeIds }, null, 2), { mode: 0o600, flag: 'wx' });
      return freeIds.length;
    } catch {
      return 0;
    }
  }
}
