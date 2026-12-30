// Provider and entry leaderboards (E84-T05). Every row is computed from
// captured turns, never hand-entered. The full score is 6 × 7 × 8 = 336 from
// design section 5: intact, linked, and constraint-and-adaptation. Only turns
// whose recorded grade reaches it enter the entries board.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export const FULL_SCORE = 336;

export function scoreOf(grade) {
  if (!grade) return 0;
  const value = Number(grade.score ?? grade.value ?? 0);
  return Number.isFinite(value) ? value : 0;
}

export class Leaderboard {
  constructor({ dir = process.env.PNEUMA_LEADERBOARD_DIR || path.join(os.homedir(), '.pneumeral', 'leaderboard'), now = () => new Date() } = {}) {
    this.dir = dir;
    this.file = path.join(dir, 'leaderboard.json');
    this.now = now;
    this.providers = new Map();
    this.entries = [];
    this._load();
  }

  _load() {
    try {
      const saved = JSON.parse(fs.readFileSync(this.file, 'utf8'));
      for (const [id, aggregate] of Object.entries(saved.providers || {})) {
        this.providers.set(id, aggregate);
      }
      this.entries = Array.isArray(saved.entries) ? saved.entries : [];
    } catch {
      this.providers = new Map();
      this.entries = [];
    }
  }

  _save() {
    fs.mkdirSync(this.dir, { recursive: true, mode: 0o700 });
    const body = {
      providers: Object.fromEntries(this.providers),
      entries: this.entries.slice(-500),
    };
    fs.writeFileSync(this.file, JSON.stringify(body, null, 2), { mode: 0o600 });
  }

  recordTurn({ provider, prompt, reply, grade = null, pii = null, turnId = null }) {
    const score = scoreOf(grade);
    const aggregate = this.providers.get(provider) || {
      id: provider,
      turns: 0,
      fullScoreTurns: 0,
      totalScore: 0,
      redactions: 0,
    };
    aggregate.turns += 1;
    aggregate.totalScore += score;
    if (score >= FULL_SCORE) aggregate.fullScoreTurns += 1;
    if (pii && pii.redacted) {
      aggregate.redactions += Object.values(pii.redacted).reduce((a, b) => a + b, 0);
    }
    aggregate.lastTurnAt = this.now().toISOString();
    this.providers.set(provider, aggregate);

    if (score >= FULL_SCORE) {
      this.entries.push({
        id: turnId || `entry-${this.entries.length + 1}`,
        provider,
        prompt: String(prompt || ''),
        reply: String(reply || ''),
        grade,
        score,
        at: aggregate.lastTurnAt,
      });
    }
    this._save();
  }

  providerBoard() {
    return [...this.providers.values()].map((p) => ({
      id: p.id,
      turns: p.turns,
      fullScoreTurns: p.fullScoreTurns,
      complianceRate: p.turns ? Number((p.fullScoreTurns / p.turns).toFixed(4)) : 0,
      averageScore: p.turns ? Number((p.totalScore / p.turns).toFixed(2)) : 0,
      redactions: p.redactions,
      lastTurnAt: p.lastTurnAt || null,
    })).sort((a, b) =>
      b.complianceRate - a.complianceRate ||
      b.averageScore - a.averageScore ||
      b.turns - a.turns ||
      a.id.localeCompare(b.id));
  }

  entriesBoard({ limit = 50 } = {}) {
    return this.entries.slice(-limit).reverse();
  }

  report() {
    return {
      fullScore: FULL_SCORE,
      providers: this.providerBoard(),
      entries: this.entriesBoard(),
    };
  }
}
