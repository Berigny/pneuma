// PII pseudonymisation for external inference (E84-T04).
// Deterministic HMAC-SHA256 tokens keyed by a vault-local secret, so the same
// value maps to the same token across turns and models. The key and the
// token map never leave this machine and are never sent to a provider.
// Detection is deliberately plain code: email, phone and secret patterns plus
// explicitly registered terms. It is not a guarantee that all PII is found;
// every turn reports what was redacted, and unmatched tokens stay redacted.

import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const DETECTORS = [
  { class: 'email', pattern: /[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}/g },
  { class: 'phone', pattern: /(?:\+?\d{1,3}[\s.-]?)?(?:\(\d{2,4}\)[\s.-]?)?\d{2,4}[\s.-]\d{3,4}[\s.-]?\d{3,4}/g },
  { class: 'secret', pattern: /\b(?:sk|api|key|token|secret|bearer)[-_][A-Za-z0-9_-]{12,}\b/gi },
];

function tokenPattern() {
  return /\[PII-[A-Z]+-[0-9a-f]{8}\]/g;
}

// Node's creation mode cannot set a Windows ACL. Restrict a new, empty
// file to its owner before writing any key or mapping. Leave an existing
// file's permissions alone.
function writePrivate(file, text, fresh) {
  if (process.platform === 'win32' && fresh) {
    const fd = fs.openSync(file, 'wx');
    try {
      const shell = path.join(process.env.SystemRoot, 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');
      execFileSync(shell, ['-NoProfile', '-NonInteractive', '-Command', `
        $ErrorActionPreference = 'Stop'
        $user = [System.Security.Principal.WindowsIdentity]::GetCurrent().User
        $acl = [System.Security.AccessControl.FileSecurity]::new()
        $acl.SetOwner($user)
        $acl.SetAccessRuleProtection($true, $false)
        $acl.AddAccessRule([System.Security.AccessControl.FileSystemAccessRule]::new($user, 'FullControl', 'Allow'))
        [System.IO.File]::SetAccessControl($env:PII_NEW_FILE, $acl)
      `], { windowsHide: true, stdio: 'pipe', env: {
        SystemRoot: process.env.SystemRoot, PII_NEW_FILE: file,
      } });
      fs.writeFileSync(fd, text);
    } finally {
      fs.closeSync(fd);
    }
    return;
  }
  fs.writeFileSync(file, text, { mode: 0o600, flag: fresh ? 'wx' : 'w' });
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
    if (fs.existsSync(this.keyPath)) {
      this.key = fs.readFileSync(this.keyPath, 'utf8').trim();
      if (!this.key) throw new Error('Empty pseudonymisation key');
    } else {
      this.key = crypto.randomBytes(32).toString('hex');
      writePrivate(this.keyPath, this.key, true);
    }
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
    writePrivate(this.mapPath, JSON.stringify(Object.fromEntries(this.map), null, 2), !fs.existsSync(this.mapPath));
  }

  registerTerm(value, piiClass = 'term') {
    if (value && value.length >= 3) this.terms.push({ class: piiClass, value });
  }

  token(piiClass, value) {
    const cacheKey = piiClass + '::' + value;
    if (this.reverse.has(cacheKey)) return this.reverse.get(cacheKey);
    const digest = crypto.createHmac('sha256', this.key).update(cacheKey).digest('hex').slice(0, 8);
    const token = `[PII-${piiClass.toUpperCase()}-${digest}]`;
    this.map.set(token, { class: piiClass, value });
    this.reverse.set(cacheKey, token);
    return token;
  }

  tokenize(text) {
    let output = String(text);
    const counts = {};
    const redact = (piiClass, value) => {
      const token = this.token(piiClass, value);
      counts[piiClass] = (counts[piiClass] || 0) + 1;
      return token;
    };
    for (const { class: piiClass, pattern } of DETECTORS) {
      output = output.replace(pattern, (match) => redact(piiClass, match));
    }
    for (const { class: piiClass, value } of this.terms) {
      output = output.split(value).join(redact(piiClass, value));
    }
    return { text: output, counts };
  }

  restore(text) {
    let output = String(text);
    const restored = [];
    const unmatched = new Set();
    for (const token of output.match(tokenPattern()) || []) {
      if (this.map.has(token)) {
        restored.push(token);
      } else {
        unmatched.add(token);
      }
    }
    for (const token of restored) {
      output = output.split(token).join(this.map.get(token).value);
    }
    this._save();
    return { text: output, restored: restored.length, unmatched: [...unmatched] };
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
