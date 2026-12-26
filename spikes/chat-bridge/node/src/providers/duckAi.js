// Duck.ai provider driven by Playwright.
// Uses a disposable context per reply (1 reply per thread).

import { chromium } from 'playwright';
import { Provider } from '../provider.js';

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

      const inputSel = this.selectors.input || 'textarea[name*="message"], textarea[placeholder*="Ask"], div[contenteditable="true"][data-placeholder]';
      const inputEl = page.locator(inputSel).first();
      await inputEl.waitFor({ state: 'visible', timeout: this.timeoutMs });
      await inputEl.fill(promptText);

      const askSel = this.selectors.ask || 'button:has-text("Ask")';
      await page.locator(askSel).first().click();

      // Wait for a new reply block. The page labels replies with "Duck.ai said"
      // and the model name, followed by the reply paragraphs.
      await page.waitForFunction(
        () => {
          const headings = Array.from(document.querySelectorAll('h3, h2, div, span'));
          return headings.some((h) => h.textContent && h.textContent.trim() === 'Duck.ai said');
        },
        { timeout: this.timeoutMs }
      );

      // Give streaming a moment to settle.
      await page.waitForTimeout(1500);

      const text = await page.evaluate(() => {
        const all = Array.from(document.querySelectorAll('p, div'));
        const said = all.find((el) => el.textContent.trim() === 'Duck.ai said');
        if (!said) return '';
        // Find the next sibling container that holds the reply text.
        let container = said.nextElementSibling;
        while (container && container.textContent.trim() === '') {
          container = container.nextElementSibling;
        }
        if (container) return container.innerText || container.textContent || '';
        // Fallback: return the last substantial paragraph on the page.
        const paras = Array.from(document.querySelectorAll('p')).map((p) => p.innerText.trim()).filter((t) => t.length > 10);
        return paras[paras.length - 1] || '';
      });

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
