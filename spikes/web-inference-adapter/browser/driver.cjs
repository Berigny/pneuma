'use strict';

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const cases = new Set(['hello', 'retry', 'banned', 'stall']);
const doneSelector = '#last-reply[data-state="done"]';

// Chromium's CDP pipe uses NUL-terminated JSON. Spawn without detaching so
// Chromium inherits the supervisor's job or process group.
function openBrowser(executable, headless) {
  const wayland = !headless && process.platform === 'linux' && process.env.WAYLAND_DISPLAY &&
    (process.env.XDG_SESSION_TYPE === 'wayland' || !process.env.DISPLAY);
  const child = spawn(executable, [
    '--remote-debugging-pipe',
    '--user-data-dir=' + path.join(os.tmpdir(), 'profile'),
    '--no-startup-window',
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-background-networking',
    '--disable-breakpad',
    '--disable-component-update',
    '--disable-default-apps',
    '--disable-dev-shm-usage',
    '--disable-extensions',
    '--disable-renderer-backgrounding',
    '--disable-search-engine-choice-screen',
    '--disable-crash-reporter',
    '--disable-quic',
    '--disable-sync',
    '--no-pings',
    '--no-service-autorun',
    '--password-store=basic',
    '--use-mock-keychain',
    '--host-resolver-rules=MAP * ~NOTFOUND',
    '--proxy-server=http://127.0.0.1:1',
    '--proxy-bypass-list=<-loopback>',
    ...(headless ? ['--headless=new', '--mute-audio'] : []),
    ...(wayland ? ['--ozone-platform=wayland'] : []),
  ], {
    detached: false,
    windowsHide: true,
    stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'],
  });
  const exited = new Promise(resolve => {
    child.once('exit', resolve);
    child.once('error', resolve);
  });
  const [, , , writer, reader] = child.stdio;
  let pending = Buffer.alloc(0);
  let closed = false;
  const transport = {
    send(message) {
      if (!closed) writer.write(JSON.stringify(message) + '\0');
    },
    close() {
      if (closed) return;
      closed = true;
      writer.destroy();
      reader.destroy();
      setImmediate(() => transport.onclose?.());
    },
  };
  child.once('error', () => transport.close());
  reader.once('end', () => transport.close());
  reader.once('error', () => transport.close());
  writer.once('error', () => transport.close());
  reader.on('data', chunk => {
    pending = Buffer.concat([pending, chunk]);
    let end;
    while ((end = pending.indexOf(0)) !== -1) {
      let message;
      try {
        message = JSON.parse(pending.subarray(0, end).toString('utf8'));
      } catch {
        transport.close();
        return;
      }
      pending = pending.subarray(end + 1);
      // Give Playwright a turn to install listeners after each reply.
      if (message.id !== 0) setImmediate(() => transport.onmessage?.(message));
    }
  });
  return { pid: child.pid, transport, exited };
}

async function run(onReady) {
  const [scenario, attemptText, mode] = process.argv.slice(2);
  const attempt = Number(attemptText);
  const headless = mode === 'headless';
  if (!cases.has(scenario) || !/^[1-3]$/.test(attemptText) ||
      (mode !== 'headless' && mode !== 'visible')) {
    process.exitCode = 2;
    return;
  }

  let chromium;
  try {
    ({ chromium } = require('playwright-core'));
  } catch {
    process.exitCode = 2;
    return;
  }
  const executablePath = chromium.executablePath();
  if (!fs.existsSync(executablePath)) {
    process.exitCode = 2;
    return;
  }

  const deadline = performance.now() + 6_000;
  function remaining() {
    const milliseconds = Math.floor(deadline - performance.now());
    if (milliseconds < 1) throw new Error('capture deadline');
    return milliseconds;
  }

  const fixture = fs.readFileSync(
    path.join(__dirname, '../tests/fixtures/synthetic_chat.html'), 'utf8',
  );
  const { pid, transport, exited } = openBrowser(executablePath, headless);
  let capture;
  try {
    const browser = await chromium.connectOverCDP(transport, {
      timeout: remaining(),
      noDefaults: true,
    });
    const context = await browser.newContext({
      offline: true,
      serviceWorkers: 'block',
      acceptDownloads: false,
    });
    const page = await context.newPage();
    await page.setContent(fixture, { waitUntil: 'domcontentloaded', timeout: remaining() });
    await page.evaluate(({ scenario, attempt, demo }) => {
      if (navigator.onLine) throw new Error('expected an offline context');
      window.startTurn(scenario, attempt, demo);
    }, { scenario, attempt, demo: !headless });
    if (onReady) onReady(pid);
    const done = page.locator(doneSelector);
    await done.waitFor({ state: 'attached', timeout: Math.min(2_000, remaining()) });
    const text = await done.textContent({ timeout: remaining() });
    if (typeof text !== 'string') throw new Error('missing completed text');
    capture = { text, version: browser.version(), headless };
  } finally {
    // Reserve ID zero for shutdown. Playwright's requests use positive IDs.
    transport.send({ id: 0, method: 'Browser.close' });
    await exited;
    transport.close();
  }
  process.stdout.write(JSON.stringify(capture));
}

function main(onReady) {
  // The supervisor owns Chromium even if Node exits or its watchdog stalls.
  process.stdin.once('end', () => process.exit(1));
  process.stdin.resume();
  const watchdog = setTimeout(() => process.exit(1), 7_250);
  run(onReady).catch(() => {
    process.exitCode = 1;
  }).finally(() => {
    clearTimeout(watchdog);
    process.stdin.pause();
  });
}

if (require.main === module) main();
module.exports = { main };
