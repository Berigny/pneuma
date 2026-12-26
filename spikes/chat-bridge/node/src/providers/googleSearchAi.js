// Google Search AI provider driven by Playwright.
// Extracts the AI Overview / AI Mode block from a search results page.

import { chromium } from 'playwright';
import { Provider } from '../provider.js';

export class GoogleSearchAiProvider extends Provider {
  constructor(options = {}) {
    super({ id: 'google-search-ai', label: 'Google Search AI', kind: 'playwright' });
    this.headless = options.headless !== undefined ? options.headless : true;
    this.browserBin = options.browserBin || null;
    this.timeoutMs = options.timeoutMs || 45000;
    this.region = options.region || 'en-US';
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
      const context = await browser.newContext({ locale: this.region });
      const page = await context.newPage();
      await page.goto('https://www.google.com/', { waitUntil: 'domcontentloaded' });

      const searchBox = page.locator('textarea[name="q"], input[name="q"]').first();
      await searchBox.waitFor({ state: 'visible', timeout: this.timeoutMs });
      await searchBox.fill(promptText);
      await page.keyboard.press('Enter');

      await page.waitForLoadState('domcontentloaded');
      await page.waitForTimeout(2500);

      const pageInfo = await page.evaluate(() => ({
        url: location.href,
        text: document.body ? document.body.innerText.slice(0, 2000) : '',
      }));

      if (pageInfo.url.includes('/sorry/') || /unusual traffic|automated requests/i.test(pageInfo.text)) {
        throw new Error('Google blocked the request with a CAPTCHA / unusual traffic page');
      }

      const text = await page.evaluate(() => {
        const candidates = Array.from(document.querySelectorAll('div, section, main'));
        const headingTexts = ['AI Overview', 'AI overview', 'AI Mode', 'AI mode'];
        for (const c of candidates) {
          const h = c.querySelector('h1, h2, h3, span');
          if (h && headingTexts.includes(h.textContent.trim())) {
            const body = c.innerText || c.textContent || '';
            return body.replace(h.textContent.trim(), '').trim();
          }
        }
        return '';
      });

      if (!text || text.length < 20) {
        throw new Error('no Google AI Overview/Mode text found for this query');
      }

      return {
        text: text.slice(0, 4000).trim(),
        model: 'Google Search AI',
        captureMethod: 'playwright-dom',
        providerId: this.id,
      };
    } finally {
      await browser.close();
    }
  }
}
