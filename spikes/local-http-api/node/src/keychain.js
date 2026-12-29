// Platform key custody for provider secrets (E73-T04). On macOS this uses
// the Keychain through the `security` tool; the secret travels over standard
// input, never in process arguments, and is never written to a file by us.
// DPAPI on Windows is E73-T07 and reports unsupported here.

import { spawn } from 'node:child_process';

function runSecurity(args, input) {
  return new Promise((resolve, reject) => {
    const child = spawn('security', args, { stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (d) => { stdout += d; });
    child.stderr.on('data', (d) => { stderr += d; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code === 0) resolve({ stdout, stderr });
      else reject(new Error(stderr.trim() || `security exited ${code}`));
    });
    // add-generic-password asks for the new password and a retype on
    // standard input, so the secret is written twice with newlines.
    if (input !== undefined) child.stdin.write(input + '\n' + input + '\n');
    child.stdin.end();
  });
}

export class KeychainStore {
  constructor({ platform = process.platform, run = runSecurity, service = 'pneumeral' } = {}) {
    this.platform = platform;
    this.run = run;
    this.service = service;
  }

  get backend() {
    return this.platform === 'darwin' ? 'keychain' : 'unsupported';
  }

  available() {
    return this.platform === 'darwin';
  }

  async get(account) {
    if (!this.available()) return null;
    try {
      const { stdout } = await this.run(
        ['find-generic-password', '-s', this.service, '-a', account, '-w'],
        undefined,
      );
      return String(stdout).replace(/\n$/, '') || null;
    } catch {
      return null;
    }
  }

  async set(account, secret) {
    if (!this.available()) {
      throw new Error('platform key custody is unsupported on this platform');
    }
    if (!secret) {
      throw new Error('an empty key cannot be stored');
    }
    await this.run(
      ['add-generic-password', '-U', '-s', this.service, '-a', account, '-w'],
      secret,
    );
    return { stored: true, backend: this.backend };
  }
}
