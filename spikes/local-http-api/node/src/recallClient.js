// HTTP client for vault recall through the Rust capture bridge.

export class RecallClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
  }

  async search(query, limit) {
    const target = new URL(this.baseUrl + '/search');
    if (target.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(target.hostname)
        || target.username || target.password || target.search || target.hash) {
      throw new Error('Vault search requires a local bridge');
    }
    const res = await fetch(target, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ query, limit }),
      redirect: 'error',
      // The first checked read builds the local projection. Allow a bounded
      // cold start without replaying a request or changing provider limits.
      signal: AbortSignal.timeout(30_000),
    });
    if (!res.ok) throw new Error('Local search unavailable');
    return res.json();
  }

  async next(query, limit, sessionId) {
    return this.recall(query, limit, undefined, sessionId);
  }

  async recall(query, limit = 6, binding, nextSession) {
    const res = await fetch(`${this.baseUrl}/recall`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ query, limit, binding, next_session: nextSession }),
    });
    if (!res.ok) {
      const body = await res.text();
      throw new Error(`recall failed (${res.status}): ${body}`);
    }
    return res.json();
  }
}
