// HTTP client for vault recall through the Rust capture bridge.

export class RecallClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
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
