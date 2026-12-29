// HTTP client for the first-run onboarding state stored beside the vault.

export class OnboardingClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
  }

  async get() {
    const res = await fetch(`${this.baseUrl}/onboarding`);
    if (!res.ok) {
      throw new Error(`onboarding fetch failed (${res.status})`);
    }
    return res.json();
  }

  async set(update) {
    const res = await fetch(`${this.baseUrl}/onboarding`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(update),
    });
    if (!res.ok) {
      const text = await res.text();
      throw new Error(`onboarding save failed (${res.status}): ${text}`);
    }
    return res.json();
  }
}
