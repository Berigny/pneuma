// OpenRouter OAuth PKCE connection (E84-T01). One click opens the provider's
// authorization page in the person's browser; a loopback callback receives
// the code, and the exchanged user-controlled key goes to platform custody.
// No client registration is required by the provider's PKCE flow.

import crypto from 'node:crypto';
import http from 'node:http';
import { spawn } from 'node:child_process';
import { preferenceFile, readPreferences } from './preferences.js';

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
      method: 'POST',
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
    if (!res.ok || !data.key) {
      const detail = data.error?.message || data.error || text.slice(0, 200);
      throw new Error(`OpenRouter key exchange failed (${res.status}): ${detail}`);
    }

    const created = await this.customProviders.add({
      label: 'OpenRouter',
      base_url: 'https://openrouter.ai/api/v1',
      model,
      api_key: data.key,
    });
    const preferencesSeeded = await this.seedPreferences(data.key);
    return { ...created, connected: true, preferencesSeeded };
  }

  async seedPreferences(apiKey) {
    if (Object.keys(readPreferences()).length) return 0;
    try {
      const res = await this.fetchImpl('https://openrouter.ai/api/v1/models', {
        headers: { authorization: `Bearer ${apiKey}` },
      });
      const data = await res.json();
      if (!res.ok || !Array.isArray(data.data)) return 0;
      const freeIds = data.data
        .filter((m) => Number(m.pricing?.prompt) === 0 && Number(m.pricing?.completion) === 0 && m.id)
        .map((m) => m.id)
        .sort()
        .slice(0, 8);
      if (!freeIds.length) return 0;
      const file = preferenceFile();
      const current = readPreferences(file);
      if (Object.keys(current).length) return 0;
      const { mkdirSync, writeFileSync } = await import('node:fs');
      const { dirname } = await import('node:path');
      mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
      writeFileSync(file, JSON.stringify({ openrouter: freeIds }, null, 2), { mode: 0o600 });
      return freeIds.length;
    } catch {
      return 0;
    }
  }
}
