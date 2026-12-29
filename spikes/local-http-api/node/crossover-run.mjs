// One cold app lifetime. The parent waits for this whole process before reopening.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const [python, bridge, scratch, manifest] = process.argv.slice(2);
let input = '';
for await (const data of process.stdin) input += data;
const { turns, screenshot } = JSON.parse(input);
const server = fileURLToPath(new URL('./cited-chat.mjs', import.meta.url));
const app = spawn(process.execPath, [server, python, bridge, '--crossover', scratch, manifest],
  { env: { ...process.env, PNEUMA_TRIAL_PIPE: '1' }, stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true });
const exited = once(app, 'close');
const lines = createInterface({ input: app.stdout })[Symbol.asyncIterator]();
let browser;
try {
  const { value: url } = await lines.next();
  assert.match(url, /^http:\/\/127\.0\.0\.1:\d+$/);
  browser = await chromium.launch({ channel: process.env.PNEUMA_BROWSER || undefined, headless: true });
  const page = await browser.newPage({ viewport: { width: 1360, height: 814 } });
  page.setDefaultTimeout(180000);
  await page.goto(url);
  assert.equal(await page.locator('.turn').count(), 0);
  let previous;
  for (const [mode, prompt] of turns) {
    if (mode !== previous) {
      await page.click('#model-btn');
      await page.click('[data-model="' + mode + '"]');
      previous = mode;
    }
    await page.fill('#stage-input', prompt);
    const response = page.waitForResponse(r => r.url() === url + '/api/chat');
    await page.click('#send');
    const http = await response;
    assert.equal(http.status(), 200);
    const result = await http.json();
    await page.waitForSelector('.turn:first-child:not(.busy)');
    assert.equal(await page.textContent('#display-reply'), result.reply);
    assert.equal(result.provider, mode);
    const link = page.locator('.turn:first-child .conn-underline');
    assert.equal(await link.count(), Number(result.cited));
    if (result.cited) {
      await link.click();
      await page.waitForSelector('#sources[open] mark');
      assert.equal(await page.locator('#sources mark').first().textContent(), result.reply);
      const id = await page.locator('#source-cards .rc-id').first().textContent();
      assert.ok(id.includes(result.contextUsed[0].id));
      await page.keyboard.press('Escape');
    }
    if (prompt.endsWith('?')) console.log(mode, prompt, result.reply);
    if (prompt.endsWith('?') && mode === 'c' && turns.find(t => t[1].endsWith('?'))[1] === prompt) {
      await page.screenshot({ path: screenshot });
    }
  }
  console.log('Verified', turns.length, 'turns in browser', browser.version());
} finally {
  app.stdin.end();
  if (browser) await browser.close();
  const [status] = await exited;
  assert.equal(status, 0);
}
