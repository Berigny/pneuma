// Monetary amounts are integer millionths of USD. Rates are per million tokens.
import { DatabaseSync } from 'node:sqlite';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

export const defaultPreferences = Object.freeze({
  mode: 'balanced', privacy: 'prefer-local', targetMs: 5000,
  maxInput: 1_000_000, maxOutput: 4_000_000, monthly: 0,
  discover: true, automatic: false, allowContactTokens: false,
});

export function validPreferences(p) {
  return !!p && Object.keys(p).length === Object.keys(defaultPreferences).length
    && ['balanced', 'quality', 'speed', 'cost'].includes(p.mode)
    && ['prefer-local', 'local-only', 'permitted'].includes(p.privacy)
    && Number.isInteger(p.targetMs) && p.targetMs >= 1 && p.targetMs <= 600000
    && [p.maxInput, p.maxOutput, p.monthly].every(x => Number.isSafeInteger(x) && x >= 0 && x <= 1_000_000_000_000)
    && typeof p.allowContactTokens === 'boolean' && typeof p.discover === 'boolean' && typeof p.automatic === 'boolean';
}

export function quote(input, output, rates) {
  const total = BigInt(input) * BigInt(rates.inputRate) + BigInt(output) * BigInt(rates.outputRate);
  return Number((total + 999999n) / 1000000n);
}

// A reservation survives process exit. Missing usage never frees the reservation.
// The ledger contains no requests, replies, credentials or memory identifiers.
export class InferencePolicy {
  #db;
  constructor({ file = process.env.PNEUMA_ROUTING_FILE || path.join(os.homedir(), '.pneumeral', 'routing.sqlite'),
    now = Date.now } = {}) {
    this.file = file;
    this.now = now;
  }

  get db() {
    if (this.#db) return this.#db;
    if (this.file !== ':memory:') {
      fs.mkdirSync(path.dirname(this.file), { recursive: true, mode: 0o700 });
      fs.closeSync(fs.openSync(this.file, 'a', 0o600));
    }
    const db = new DatabaseSync(this.file);
    db.exec(`PRAGMA busy_timeout=2500;
      CREATE TABLE IF NOT EXISTS preferences (id INTEGER PRIMARY KEY, data TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS turns (
        id INTEGER PRIMARY KEY, month TEXT, started INTEGER, task TEXT, provider TEXT, model TEXT,
        revision TEXT, reason TEXT, amount INTEGER, elapsed INTEGER, status TEXT
      );
      CREATE TABLE IF NOT EXISTS evaluations (
        turn INTEGER PRIMARY KEY REFERENCES turns(id), baseline TEXT, cases INTEGER,
        correct INTEGER, abstentions INTEGER, expected INTEGER, grade INTEGER
      );
      CREATE TABLE IF NOT EXISTS trial_records (
        turn INTEGER PRIMARY KEY REFERENCES turns(id), evaluationDigest TEXT NOT NULL
      );
      CREATE TABLE IF NOT EXISTS job_quotes (
        turn INTEGER PRIMARY KEY REFERENCES turns(id), estimate INTEGER, ceiling INTEGER
      );
      CREATE TABLE IF NOT EXISTS reply_grades (
        turn INTEGER PRIMARY KEY REFERENCES turns(id), grade INTEGER CHECK(grade BETWEEN 0 AND 336)
      );
      CREATE INDEX IF NOT EXISTS by_month ON turns(month);`);
    this.#db = db;
    return db;
  }

  close() { this.#db?.close(); this.#db = undefined; }
  get month() { return new Date(this.now()).toISOString().slice(0, 7); }

  preferences() {
    if (!this.#db && this.file !== ':memory:' && !fs.existsSync(this.file)) return { ...defaultPreferences };
    const record = this.db.prepare('SELECT data FROM preferences WHERE id=1').get();
    const p = record ? JSON.parse(record.data) : { ...defaultPreferences };
    if (p && !Object.hasOwn(p, 'allowContactTokens')) p.allowContactTokens = false;
    if (!validPreferences(p)) throw new Error('Invalid saved preferences');
    return p;
  }

  save(p) {
    if (!validPreferences(p)) throw new TypeError('Invalid routing preferences');
    this.db.prepare('INSERT OR REPLACE INTO preferences VALUES (1, ?)').run(JSON.stringify(p));
  }

  used(month = this.month) {
    return this.db.prepare('SELECT COALESCE(SUM(amount),0) AS used FROM turns WHERE month=?').get(month).used;
  }

  // Scope delivery observations to this exact evaluation. A model change,
  // a new task or a replacement baseline starts with no delivery history.
  observations({ providerId, modelId, descriptorDigest, baselineDigest, task }, report) {
    return this.db.prepare(`SELECT COUNT(*) AS calls,
      COALESCE(SUM(status IN ('measured','unconfirmed')), 0) AS delivered,
      ROUND(AVG(CASE WHEN status IN ('measured','unconfirmed') THEN elapsed END)) AS latencyMs
      FROM turns JOIN evaluations ON evaluations.turn=turns.id
      LEFT JOIN trial_records ON trial_records.turn=turns.id
      WHERE month=? AND provider=? AND model=? AND revision=? AND task=? AND baseline=?
      AND evaluationDigest IS ? AND cases=? AND correct=? AND expected=? AND abstentions=? AND grade IS ?`)
      .get(this.month, providerId, modelId, descriptorDigest, task, baselineDigest, report.evaluationDigest ?? null,
        report.cases, report.correct, report.silenceCases, report.correctSilence, report.meanGrade);
  }

  // Attach only the trusted capture receipt, never a worker-supplied score.
  // This display aggregate cannot grant admission or change a vault grade.
  attachGrade(turn, receipt) {
    const score = receipt?.reply_grade?.score;
    if (receipt?.written !== 'new' || typeof score !== 'string' || !/^(0|[1-9][0-9]{0,2})$/.test(score)
        || Number(score) > 336 || !/^sha256:[0-9a-f]{64}$/.test(receipt.reply_id)) return;
    this.db.prepare(`INSERT OR IGNORE INTO reply_grades(turn,grade)
      SELECT id,? FROM turns WHERE id=? AND status IN ('measured','unconfirmed')`).run(Number(score), turn);
  }

  summary() {
    const month = this.month;
    return { preferences: this.preferences(), used: this.used(month), month,
      history: this.db.prepare(`SELECT provider, model, revision, task, COUNT(*) AS calls,
        SUM(amount) AS chargedOrReserved, SUM(status='measured') AS measured,
        SUM(status IN ('measured','unconfirmed')) AS delivered,
        SUM(status='failed') AS failures, ROUND(AVG(elapsed)) AS latencyMs,
        baseline, cases, correct, abstentions, expected, evaluations.grade, evaluationDigest,
        COUNT(job_quotes.estimate) AS quoted, SUM(job_quotes.estimate) AS estimates,
        SUM(job_quotes.ceiling) AS ceilings,
        COUNT(reply_grades.grade) AS graded, SUM(reply_grades.grade=336) AS fullScores,
        ROUND(AVG(reply_grades.grade),2) AS averageGrade
        FROM turns LEFT JOIN evaluations ON evaluations.turn=turns.id
        LEFT JOIN trial_records ON trial_records.turn=turns.id
        LEFT JOIN reply_grades ON reply_grades.turn=turns.id
        LEFT JOIN job_quotes ON job_quotes.turn=turns.id WHERE month=?
        GROUP BY provider,model,revision,task,baseline,cases,correct,abstentions,expected,evaluations.grade,evaluationDigest
        ORDER BY MAX(id) DESC LIMIT 100`).all(month) };
  }

  reserve(route) {
    const { providerId, modelId, digest, task, reserve, preferences } = route;
    this.db.exec('BEGIN IMMEDIATE');
    try {
      const month = this.month;
      if (!Number.isSafeInteger(reserve) || reserve < 0 || !preferences.automatic
          || JSON.stringify(preferences) !== JSON.stringify(this.preferences())
          || this.used(month) + reserve > preferences.monthly) throw new Error('Policy changed');
      const row = this.db.prepare(`INSERT INTO turns
        (month,started,task,provider,model,revision,reason,amount,status)
        VALUES (?,?,?,?,?,?,?,?,'reserved')`).run(month, this.now(), task, providerId, modelId,
        digest, preferences.mode + '/' + preferences.privacy, reserve);
      if (route.ceiling !== undefined) {
        this.db.prepare('INSERT INTO job_quotes VALUES (?,?,?)').run(row.lastInsertRowid, route.estimate, route.ceiling);
      }
      if (route.report) {
        const r = route.report;
        this.db.prepare('INSERT INTO evaluations VALUES (?,?,?,?,?,?,?)')
          .run(row.lastInsertRowid, r.baselineDigest, r.cases, r.correct, r.correctSilence, r.silenceCases, r.meanGrade);
        if (r.evaluationDigest) this.db.prepare('INSERT INTO trial_records VALUES (?,?)')
          .run(row.lastInsertRowid, r.evaluationDigest);
      }
      this.db.exec('COMMIT');
      return row.lastInsertRowid;
    } catch (err) {
      this.db.exec('ROLLBACK');
      throw err;
    }
  }

  finish(id, route, elapsed, usage, failed) {
    const input = usage?.prompt_tokens;
    const output = usage?.completion_tokens;
    const measured = !failed && Number.isSafeInteger(input) && input > 0 && Number.isSafeInteger(output)
      && output >= 0 && input + output <= route.context;
    const amount = measured ? quote(input, output, route) : route.reserve;
    this.db.prepare("UPDATE turns SET elapsed=?,amount=?,status=? WHERE id=? AND status='reserved'")
      .run(elapsed, amount, failed ? 'failed' : measured ? 'measured' : 'unconfirmed', id);
  }
}
