// Duck.ai provider driven by Playwright.
// Uses a disposable context per reply (1 reply per thread).

import { chromium } from 'playwright';
import { Provider } from '../provider.js';

const UI_NOISE = [
  'Duck.ai',
  'New Chat',
  'New Voice Chat',
  'New Image',
  'Settings & More',
  'Privacy protected',
  'We don\'t track you',
  'Privacy Policy',
  'Terms of Service',
  'Learn more',
  'All chats are private',
  '2nd Opinion',
  'Jump to latest response',
  'Tools',
  'Fast',
];

function isUiNoise(text) {
  const t = text.trim();
  if (!t || t.length < 15) return true;
  if (UI_NOISE.some((n) => t === n || t.startsWith(n))) return true;
  return false;
}

async function extractDuckReply(page, promptText) {
  return page.evaluate(
    ({ promptText, noiseList }) => {
      function isNoise(text) {
        const t = (text || '').trim();
        if (!t || t.length < 15) return true;
        return noiseList.some((n) => t === n || t.startsWith(n));
      }
      const promptPrefix = promptText.slice(0, 40);

      // Strategy 1: find "Duck.ai said" heading and return the next non-model paragraph.
      const all = Array.from(document.querySelectorAll('*'));
      for (let i = all.length - 1; i >= 0; i--) {
        const el = all[i];
        if ((el.textContent || '').trim() === 'Duck.ai said') {
          // Search following elements in document order for the reply paragraph.
          const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, null);
          let past = false;
          while (walker.nextNode()) {
            const node = walker.currentNode;
            if (node === el.firstChild || (el.contains && el.contains(node))) {
              past = true;
            }
            if (!past) continue;
            const txt = node.textContent.trim();
            if (txt.length < 5) continue;
            if (isNoise(txt)) continue;
            if (txt.startsWith(promptPrefix)) continue;
            return txt;
          }
        }
      }

      // Strategy 2: collect candidate text blocks and return the last good one.
      const candidates = Array.from(document.querySelectorAll('p, div'))
        .map((el) => el.innerText ? el.innerText.trim() : '')
        .filter((t) => !isNoise(t) && !t.startsWith(promptPrefix) && !t.includes('\n\n'));
      return candidates[candidates.length - 1] || '';
    },
    { promptText, noiseList: UI_NOISE }
  );
}

export class DuckAiProvider extends Provider {
  constructor(options = {}) {
    super({ id: 'duck-ai', label: 'Duck.ai', kind: 'playwright' });
    this.pageUrl = options.pageUrl || 'https://duck.ai/chat?ia=chat';
    this.headless = options.headless !== undefined ? options.headless : true;
    this.browserBin = options.browserBin || null;
    this.cdpUrl = options.cdpUrl || null;
    this.userDataDir = options.userDataDir || null;
    this.timeoutMs = options.timeoutMs || 60000;
    this.selectors = options.selectors || {};
    this._context = null;
  }

  async _getContext() {
    if (this._context) return this._context;
    if (this.userDataDir) {
      this._context = await chromium.launchPersistentContext(this.userDataDir, {
        headless: this.headless,
        executablePath: this.browserBin || undefined,
        args: [
          '--disable-background-networking',
          '--disable-component-update',
          '--disable-domain-reliability',
          '--disable-sync',
          '--no-first-run',
        ],
      });
      return this._context;
    }
    if (this.cdpUrl) {
      const browser = await chromium.connectOverCDP(this.cdpUrl);
      this._context = browser.contexts()[0];
      return this._context;
    }
    const browser = await chromium.launch({
      headless: this.headless,
      executablePath: this.browserBin || undefined,
      args: ['--disable-background-networking', '--no-first-run'],
    });
    this._context = await browser.newContext();
    return this._context;
  }

  async complete(_sessionId, input) {
    const promptText = this.promptText(input);
    const context = await this._getContext();
    const page = await context.newPage();
    try {
      await page.goto(this.pageUrl, { waitUntil: 'domcontentloaded' });

      const continueBtn = page.locator('button:has-text("Continue")').first();
      if (await continueBtn.isVisible({ timeout: 3000 }).catch(() => false)) {
        await continueBtn.click();
        await page.waitForTimeout(500);
      }

      const inputSel = this.selectors.input || 'textarea[placeholder*="Ask"], textarea[name*="message"], div[contenteditable="true"]';
      const inputEl = page.locator(inputSel).first();
      await inputEl.waitFor({ state: 'visible', timeout: this.timeoutMs });
      await inputEl.fill(promptText);

      const askSel = this.selectors.ask || 'button:has-text("Ask")';
      const askBtn = page.locator(askSel).first();
      if (await askBtn.isEnabled({ timeout: 5000 }).catch(() => false)) {
        await askBtn.click();
      } else {
        await page.keyboard.press('Enter');
      }

      // Poll until the reply text stops changing or timeout.
      const deadline = Date.now() + this.timeoutMs;
      let text = '';
      let lastText = '';
      while (Date.now() < deadline) {
        await page.waitForTimeout(1500);
        text = await extractDuckReply(page, promptText);
        if (text && text === lastText) break;
        lastText = text;
      }

      if (!text || text.trim().length === 0) {
        throw new Error('no reply text extracted from Duck.ai');
      }

      return {
        text: text.trim(),
        model: 'Duck.ai',
        captureMethod: 'playwright-dom',
        providerId: this.id,
      };
    } finally {
      // Leave page open only if needed; close page to keep context clean.
      await page.close().catch(() => {});
    }
  }
}
