// Duck.ai provider driven by Playwright.
// Uses a disposable context per reply (1 reply per thread).

import { chromium } from 'playwright';
import { Provider } from '../provider.js';

async function extractDuckReply(page) {
  return page.evaluate(() => {
    const all = Array.from(document.querySelectorAll('p, div, span'));
    for (let i = all.length - 1; i >= 0; i--) {
      const el = all[i];
      const t = (el.textContent || '').trim();
      if (t === 'Duck.ai said') {
        const parent = el.parentElement;
        if (parent) {
          let next = parent.nextElementSibling;
          while (next && next.innerText.trim().length < 2) {
            next = next.nextElementSibling;
          }
          if (next) return next.innerText.trim();
        }
      }
    }
    const paras = Array.from(document.querySelectorAll('p'))
      .map((p) => p.innerText.trim())
      .filter((t) => t.length > 15 && !t.startsWith('Privacy') && !t.includes('Terms'));
    return paras[paras.length - 1] || '';
  });
}

export class DuckAiProvider extends Provider {
  constructor(options = {}) {
    super({ id: 'duck-ai', label: 'Duck.ai', kind: 'playwright' });
    this.pageUrl = options.pageUrl || 'https://duck.ai/chat?ia=chat';
    this.headless = options.headless !== undefined ? options.headless : true;
    this.browserBin = options.browserBin || null;
    this.timeoutMs = options.timeoutMs || 45000;
    this.selectors = options.selectors || {};
  }

  async complete(_sessionId, input) {
    const promptText = this.promptText(input);
    const browser = await chromium.launch({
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

    try {
      const context = await browser.newContext();
      const page = await context.newPage();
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

      await page.waitForTimeout(4000);
      let text = '';
      for (let i = 0; i < 8; i++) {
        text = await extractDuckReply(page);
        if (text && text.length > 2) {
          await page.waitForTimeout(1500);
          const later = await extractDuckReply(page);
          if (later === text) break;
          text = later;
        }
        await page.waitForTimeout(1000);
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
      await browser.close();
    }
  }
}
