// HTTP client for vault recall through the Rust capture bridge.

export class RecallClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
  }

  async recall(query, limit = 6) {
    const res = await fetch(`${this.baseUrl}/recall`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ query, limit }),
    });
    if (!res.ok) {
      const body = await res.text();
      throw new Error(`recall failed (${res.status}): ${body}`);
    }
    return res.json();
  }
}
