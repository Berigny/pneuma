// PII pseudonymisation for external inference (E84-T04).
// Provider calls use a fresh key per request. Values repeat within that
// request only. The standalone vault retains its own key. The key and the
// token map never leave this machine and are never sent to a provider.
// Detection is deliberately plain code: email, phone and secret patterns plus
// explicitly registered terms. It is not a guarantee that all PII is found;
// every turn reports what was redacted, and unmatched tokens stay redacted.

import { writePrivate } from './privateFile.js';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const DETECTORS = [
  { class: 'email', pattern: /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/g },
  { class: 'phone', pattern: /(?:\+?\d{1,3}[\s.-]?)?(?:\(\d{2,4}\)[\s.-]?)?\d{2,4}[\s.-]\d{3,4}[\s.-]?\d{3,4}/g },
  { class: 'phone', pattern: /(?<![\w+])\+?\d{9,15}(?!\w)/g },
  { class: 'secret', pattern: /\b(?:bearer\s+|(?:api[-_ ]?key|token|secret|password)\s*[:=]\s*)[^\s,;]+/gi },
  { class: 'secret', pattern: /\b(?:sk|api|key|token|secret|bearer)[-_][A-Za-z0-9_-]{12,}\b/gi },
];

function tokenPattern() {
  return /\[PII-[A-Z]+-(?:[0-9a-f]{8}|[0-9a-f]{32})\]/g;
}

export class PiiVault {
  constructor({ dir = process.env.PNEUMA_PII_DIR || path.join(os.homedir(), '.pneumeral', 'pii') } = {}) {
    this.dir = dir;
    this.terms = [];
    this.map = new Map();
    this.reverse = new Map();
    // A single disclosure may use an isolated, memory-only token table.
    if (dir === null) {
      this.key = crypto.randomBytes(32).toString('hex');
    } else {
      this.keyPath = path.join(dir, 'pii.key');
      this.mapPath = path.join(dir, 'pii-map.json');
      this._load();
    }
  }

  _load() {
    fs.mkdirSync(this.dir, { recursive: true, mode: 0o700 });
    if (!fs.existsSync(this.keyPath)) {
      // Publish a completely written, private file. A competing first
      // opener may win, but can never replace or observe a partial key.
      const stage = fs.mkdtempSync(path.join(this.dir, '.pii-'));
      const candidate = path.join(stage, 'key');
      try {
        writePrivate(candidate, crypto.randomBytes(32).toString('hex'), true);
        try {
          fs.linkSync(candidate, this.keyPath);
        } catch (err) {
          if (err.code !== 'EEXIST') throw err;
        }
      } finally {
        fs.rmSync(candidate, { force: true });
        fs.rmdirSync(stage);
      }
    }
    this.key = fs.readFileSync(this.keyPath, 'utf8').trim();
    if (!this.key) throw new Error('Empty pseudonymisation key');
    if (fs.existsSync(this.mapPath)) {
      try {
        const saved = JSON.parse(fs.readFileSync(this.mapPath, 'utf8'));
        for (const [token, entry] of Object.entries(saved)) {
          this.map.set(token, entry);
          this.reverse.set(entry.class + '::' + entry.value, token);
        }
      } catch {
        this.map = new Map();
        this.reverse = new Map();
      }
    }
  }

  _save() {
    if (this.dir === null) return;
    writePrivate(this.mapPath, JSON.stringify(Object.fromEntries(this.map), null, 2));
  }

  forRequest() {
    const request = new PiiVault({ dir: null });
    request.terms = this.terms.slice();
    return request;
  }

  registerTerm(value, piiClass = 'term') {
    if (typeof value !== 'string' || !/^[a-z]{1,32}$/.test(piiClass) || Object.hasOwn(Object.prototype, piiClass)) throw new TypeError('Invalid token class');
    if (value && value.length >= 3) this.terms.push({ class: piiClass, value });
  }

  token(piiClass, value) {
    const cacheKey = piiClass + '::' + value;
    if (this.reverse.has(cacheKey)) return this.reverse.get(cacheKey);
    const digest = crypto.createHmac('sha256', this.key).update(cacheKey).digest('hex').slice(0, 32);
    const token = `[PII-${piiClass.toUpperCase()}-${digest}]`;
    this.map.set(token, { class: piiClass, value });
    this.reverse.set(cacheKey, token);
    return token;
  }

  tokenize(text) {
    const source = String(text);
    const spans = [];
    for (const { class: kind, pattern } of DETECTORS) {
      for (const match of source.matchAll(pattern)) {
        spans.push({ start: match.index, end: match.index + match[0].length, kind });
      }
    }
    for (const { class: kind, value } of this.terms) {
      for (let i = source.indexOf(value); i >= 0; i = source.indexOf(value, i + 1)) {
        spans.push({ start: i, end: i + value.length, kind });
      }
    }
    // Merge overlaps before replacement. A contact embedded in a protected
    // phrase must not hide the phrase or reduce its disclosure restrictions.
    const merged = [];
    for (const span of spans.sort((a, b) => a.start - b.start)) {
      const last = merged.at(-1);
      if (!last || last.end <= span.start) merged.push(span);
      else {
        last.end = Math.max(last.end, span.end);
        if (last.kind !== span.kind) last.kind = 'protected';
      }
    }
    const counts = {};
    let output = '';
    let offset = 0;
    for (const { start, end, kind } of merged) {
      output += source.slice(offset, start) + this.token(kind, source.slice(start, end));
      counts[kind] = (counts[kind] ?? 0) + 1;
      offset = end;
    }
    return { text: output + source.slice(offset), counts };
  }

  restore(text) {
    let restored = 0;
    const unmatched = new Set();
    const output = String(text).replace(tokenPattern(), token => {
      const entry = this.map.get(token);
      if (!entry) {
        unmatched.add(token);
        return token;
      }
      restored++;
      return entry.value;
    });
    this._save();
    return { text: output, restored, unmatched: [...unmatched] };
  }

  redactState(input) {
    if (!input || typeof input !== 'object') {
      const result = this.tokenize(String(input));
      return { state: result.text, counts: result.counts };
    }
    const counts = {};
    const merge = (more) => {
      for (const [k, v] of Object.entries(more)) counts[k] = (counts[k] || 0) + v;
    };
    const redactValue = (value) => {
      if (Array.isArray(value)) return value.map(redactValue);
      if (value && typeof value === 'object') {
        return Object.fromEntries(Object.entries(value).map(([key, v]) => [key, redactValue(v)]));
      }
      if (typeof value !== 'string') return value;
      const result = this.tokenize(value);
      merge(result.counts);
      return result.text;
    };
    const state = {};
    for (const [key, value] of Object.entries(input)) {
      state[key] = key === 'model' || key === 'modelName' ? value : redactValue(value);
    }
    return { state, counts };
  }
}
