// Run in a separate process so all file handles close before the test profile
// is removed. npm uses different command interpreters on Windows and Unix.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const browser = process.argv[2] === '--browser';
const args = process.argv.slice(browser ? 3 : 2);
const dir = mkdtempSync(join(tmpdir(), 'pneumeral-tests-'));
try {
  const child = spawnSync(process.execPath, [
    '--test', ...args, browser ? 'test/browser.test.js' : 'test/*.test.js',
  ], {
    cwd: import.meta.dirname,
    stdio: 'inherit',
    windowsHide: true,
    env: {
      ...process.env,
      PNEUMA_RUN_BROWSER_TESTS: browser ? '1' : '0',
      PNEUMA_PROVIDERS_FILE: join(dir, 'providers.json'),
      PNEUMA_COMBOS_FILE: join(dir, 'combos.json'),
      PNEUMA_ROUTING_FILE: join(dir, 'routing.sqlite'),
      PNEUMA_PREFERENCES_FILE: join(dir, 'preferences.json'),
      PNEUMA_PII_DIR: join(dir, 'pii'),
      PNEUMA_LEADERBOARD_DIR: join(dir, 'leaderboard'),
      PNEUMA_BROWSER_PROFILES: join(dir, 'browser-profiles'),
    },
  });
  if (child.error) throw child.error;
  process.exitCode = child.status ?? 1;
} finally {
  rmSync(dir, { recursive: true, force: true, maxRetries: 3 });
}
