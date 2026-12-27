// HTTP client for the identity record stored in the vault.

export class IdentityClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
  }

  async get() {
    const res = await fetch(`${this.baseUrl}/identity`);
    if (!res.ok) {
      throw new Error(`identity fetch failed (${res.status})`);
    }
    return res.json();
  }

  async set(record) {
    const res = await fetch(`${this.baseUrl}/identity`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(record),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`identity save failed (${res.status}): ${text}`);
    }
    return res.json();
  }
}
