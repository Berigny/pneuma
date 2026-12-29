// HTTP client for the Rust capture bridge.

export class CaptureClient {
  constructor(baseUrl) {
    this.baseUrl = baseUrl.replace(/\/$/, '');
  }

  async recordTurn({ sessionId, turnId, model, prompt, reply, receipt }) {
    const res = await fetch(`${this.baseUrl}/record-turn`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        session_id: sessionId,
        turn_id: turnId,
        receipt,
        model,
        prompt,
        reply,
      }),
    });
    if (!res.ok) {
      const body = await res.text();
      throw new Error(`capture bridge /record-turn failed (${res.status}): ${body}`);
    }
    return res.json();
  }

  async endSession(sessionId) {
    const res = await fetch(`${this.baseUrl}/end-session`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ session_id: sessionId }),
    });
    if (!res.ok) {
      const body = await res.text();
      throw new Error(`capture bridge /end-session failed (${res.status}): ${body}`);
    }
    return res.json();
  }

  async health() {
    const res = await fetch(`${this.baseUrl}/health`);
    if (!res.ok) return false;
    const body = await res.json();
    return body.status === 'ok';
  }
}
