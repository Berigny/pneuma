// E82-T99 macOS onboarding acceptance drill (spike track).
// Fresh vault, keys and browser profile in temporary directories stand in for
// a fresh machine; this is not a wiped macOS install. The run stays offline
// except loopback, drives the five-step wizard with no user terminal work,
// captures a real turn through the offline mock provider, and finishes with
// the restore-from-recovery-key drill. Windows is excluded and unmeasured.
//
// Run: node acceptance-macos.mjs   (from spikes/local-http-api/node)

import { spawn, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { startServer } from './src/server.js';

const nodeDir = path.dirname(fileURLToPath(import.meta.url));
const spikeDir = path.resolve(nodeDir, '..');
const results = [];
let browser;
let bridgeChild;
let server;

function record(name, ok, detail = '') {
  results.push({ name, ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ' — ' + detail : ''}`);
}

async function main() {
  delete process.env.ANTHROPIC_API_KEY;
  delete process.env.PNEUMERAL;

  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'pneumeral-acceptance-'));
  const vault = path.join(root, 'vault');
  const keys = path.join(root, 'keys');
  process.env.PNEUMA_BROWSER_PROFILES = path.join(root, 'profiles');
  console.log(`Fresh-machine analogue: ${root} (temporary vault, keys and profiles)`);

  try {
    execFileSync('cargo', ['build', '--locked', '--bin', 'pneuma-local-http-api'], { cwd: spikeDir, stdio: 'pipe' });

    bridgeChild = spawn(path.join(spikeDir, 'target', 'debug', 'pneuma-local-http-api'), [], {
      env: { ...process.env, PNEUMA_CHAT_VAULT: vault, PNEUMA_CHAT_KEYS: keys },
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const bridgeUrl = await new Promise((resolve, reject) => {
      let buffer = '';
      const timer = setTimeout(() => reject(new Error('bridge did not start')), 20000);
      bridgeChild.stderr.on('data', (chunk) => {
        buffer += chunk;
        const match = buffer.match(/bridge listening at (http:\/\/\S+)/);
        if (match) {
          clearTimeout(timer);
          resolve(match[1]);
        }
      });
      bridgeChild.on('error', reject);
    });
    record('Capture bridge starts on a fresh vault', true, bridgeUrl);

    const started = await startServer({ port: 0, captureBridgeUrl: bridgeUrl, claudeApiKey: null });
    server = started.server;
    const base = started.url;

    browser = await chromium.launch({ headless: true });
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    const violations = [];
    await page.route('**/*', (route) => {
      const url = route.request().url();
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1' && host !== 'localhost') {
        violations.push(url);
        return route.abort();
      }
      return route.continue();
    });

    await page.goto(base, { waitUntil: 'networkidle' });
    await page.waitForSelector('#onboarding[open]', { timeout: 15000 });
    record('First-run wizard opens with no terminal work for the person', true);

    await page.click('#ob-content .ob-primary');
    await page.waitForSelector('#ob-key');
    const key = (await page.locator('#ob-key').textContent()).replace(/\s+/g, '');
    record('Recovery key is a real 256-bit secret shown once', key.length === 64);

    await page.fill('#ob-confirm-input', 'deadbeef');
    await page.check('#ob-safe');
    const wrongBlocked = await page.locator('#ob-recovery-next').isDisabled();
    await page.fill('#ob-confirm-input', key.slice(-8));
    const rightAllowed = !(await page.locator('#ob-recovery-next').isDisabled());
    record('Recovery confirmation gates on the real key', wrongBlocked && rightAllowed);
    await page.click('#ob-recovery-next');

    await page.waitForSelector('.ob-client');
    const tools = await page.locator('#ob-clients').textContent();
    record('Health check measures chat and bridge live', tools.includes('Capture bridge') && tools.includes('Healthy'));

    await page.click('#ob-content .ob-primary');
    await page.waitForSelector('.ob-providers');
    await page.click('[data-provider="mock"]');
    await page.click('#ob-provider-next');
    await page.waitForSelector('.ob-tour');
    record('Offline provider can be selected without any credential', true);

    await page.click('#ob-content .ob-primary');
    await page.waitForTimeout(300);
    await page.locator('#input-form').evaluate((form) => form.requestSubmit());
    await page.waitForSelector('#display-reply', { timeout: 30000 });
    const reply = await page.locator('#display-reply').textContent();
    record('Sample prompt produces a real captured turn', reply.trim().length > 0);

    await page.locator('.records').first().click();
    await page.waitForSelector('#sources[open], #sources[open=""]');
    const details = await page.locator('#turn-details').textContent();
    record('Capture receipt holds prompt and reply record ids', details.includes('sha256:'));
    await page.locator('#sources .close').click();

    const final = await (await page.request.get(`${base}/api/onboarding`)).json();
    record('Setup completes and the recovery key is never served again',
      final.state.completed === true && final.recovery_key === null);
    record('No network traffic beyond loopback', violations.length === 0,
      violations.length ? violations.slice(0, 3).join(', ') : 'offline except opted-in providers');

    const drill = execFileSync('cargo', [
      'test', '--locked', '--test', 'capture_bridge', '--test', 'onboarding_recovery',
      '--', '--format', 'pretty', '--test-threads=1',
    ], { cwd: spikeDir, encoding: 'utf8' });
    const lines = new Set(drill.split(/\r?\n/));
    const required = [
      'recovery_key_restores_vault_into_an_empty_key_store',
      'reopen_preserves_records_identity_and_onboarding_state',
      'acknowledgment_survives_stale_progress_loss_and_restart',
      'signed_identity_versions_replay_and_withdraw_without_minting_a_new_instance',
    ];
    const missing = required.filter(name => !lines.has('test ' + name + ' ... ok'));
    record('Restore-from-recovery-key drill and migration reopen', missing.length === 0, missing.join(', '));

    await browser.close();
    browser = null;
    console.log('Excluded: a wiped macOS install, Windows, and any external provider call. The mock provider stands in for inference.');
  } finally {
    if (browser) await browser.close().catch(() => {});
    if (server) server.close();
    if (bridgeChild) bridgeChild.kill();
    fs.rmSync(root, { recursive: true, force: true });
  }
}

main().then(() => {
  const failed = results.filter((r) => !r.ok);
  console.log(`\n${results.length - failed.length}/${results.length} checks passed`);
  process.exitCode = failed.length ? 1 : 0;
}).catch((err) => {
  console.error('Acceptance run failed:', err);
  process.exitCode = 1;
});
