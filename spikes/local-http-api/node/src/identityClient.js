// The bridge verifies the signed history before returning the current version.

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

  async set({ name, purpose, personality, values, operating_principles }) {
    const res = await fetch(`${this.baseUrl}/identity`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ name, purpose, personality, values, operating_principles }),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`identity save failed (${res.status}): ${text}`);
    }
    return res.json();
  }

  async withdraw(recordId) {
    const res = await fetch(`${this.baseUrl}/identity/withdraw`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ record_id: recordId }),
    });
    if (!res.ok) {
      throw new Error(`identity withdrawal failed (${res.status})`);
    }
  }
}
