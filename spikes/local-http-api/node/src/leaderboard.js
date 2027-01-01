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

// A job comparison is distinct from the evidence grade of a record. The
// evaluation samples describe quality. Delivery telemetry can only discount
// it. One successful submission alone never proves any answer correct.
export function taskPerformance({ correct, cases, calls, delivered, cost }) {
  if (![correct, cases, calls, delivered, cost].every(n => Number.isSafeInteger(n) && n >= 0)
      || !cases || correct > cases || delivered > calls) throw new Error('Invalid task observations');
  // Start with one unit of prior reliability for a freshly admitted worker.
  // Count uncertain reservations against reliability until settled.
  const numerator = BigInt(correct) * (BigInt(delivered) + 1n);
  const denominator = BigInt(cases) * (BigInt(calls) + 1n);
  const costPerFull = numerator ? (BigInt(cost) * denominator + numerator - 1n) / numerator : null;
  return {
    expectedPPM: Number(1_000_000n * numerator / denominator),
    taskPoints: Number(BigInt(FULL_SCORE) * numerator / denominator),
    costPerFull: costPerFull === null || costPerFull > BigInt(Number.MAX_SAFE_INTEGER) ? null : Number(costPerFull),
  };
}

// Price relative to the operator's input/output ceilings for the same job.
// No monetary tariff means no price penalty. Unpriced history has no value.
export function jobValue(expectedPPM, estimate, ceiling) {
  if (![expectedPPM, estimate, ceiling].every(n => Number.isSafeInteger(n) && n >= 0)
      || expectedPPM > 1_000_000 || estimate > ceiling) return null;
  const price = BigInt(estimate);
  const cap = BigInt(ceiling || 1);
  return Number(BigInt(FULL_SCORE) * BigInt(expectedPPM) * cap / (1_000_000n * (cap + price)));
}

export function taskBoard(history) {
  return history.filter(r => r.cases > 0 && r.calls > 0).map(r => {
    const cost = Math.ceil(r.chargedOrReserved / r.calls);
    const { taskPoints, costPerFull, expectedPPM } = taskPerformance({ ...r, cost });
    return { task: r.task, provider: r.provider, model: r.model, revision: r.revision, baseline: r.baseline,
      evaluationDigest: r.evaluationDigest, calls: r.calls, delivered: r.delivered, measured: r.measured,
      correct: r.correct, cases: r.cases, meanGrade: r.grade, taskPoints, costPerFull,
      value336: r.quoted === r.calls ? jobValue(expectedPPM, r.estimates, r.ceilings) : null,
      graded: r.graded, fullScores: r.fullScores ?? 0, averageGrade: r.averageGrade,
      latencyMs: r.latencyMs, chargedOrReserved: r.chargedOrReserved };
  }).sort((a, b) => a.task.localeCompare(b.task) || b.taskPoints - a.taskPoints
    || (a.costPerFull ?? Infinity) - (b.costPerFull ?? Infinity));
}
