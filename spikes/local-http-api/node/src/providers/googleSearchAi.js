// Google Search AI provider driven by Playwright.
// Extracts the AI Overview / AI Mode block from a search results page.
// Can attach to an existing Chrome instance over CDP.

import { chromium } from 'playwright';
import { Provider } from '../provider.js';

async function getContext(browser, cfg) {
  if (cfg.context) return cfg.context;
  if (cfg.userDataDir) {
    cfg.context = await chromium.launchPersistentContext(cfg.userDataDir, {
      headless: cfg.headless === true,
      executablePath: cfg.browserBin || undefined,
      args: [
        '--disable-background-networking',
        '--disable-component-update',
        '--disable-domain-reliability',
        '--disable-sync',
        '--no-first-run',
      ],
    });
    return cfg.context;
  }
  if (cfg.cdpUrl) {
    const browser = await chromium.connectOverCDP(cfg.cdpUrl);
    return browser.contexts()[0];
  }
  return browser.newContext();
}

export class GoogleSearchAiProvider extends Provider {
  constructor(options = {}) {
    super({ id: 'google-search-ai', label: 'Google Search AI', kind: 'playwright' });
    this.headless = options.headless !== undefined ? options.headless : true;
    this.browserBin = options.browserBin || null;
    this.cdpUrl = options.cdpUrl || null;
    this.userDataDir = options.userDataDir || null;
    this.timeoutMs = options.timeoutMs || 45000;
    this.region = options.region || 'en-US';
    this._context = null;
  }

  async complete(_sessionId, input) {
    const promptText = this.promptText(input);

    try {
      if (!this._context) {
        this._context = await getContext(null, {
          userDataDir: this.userDataDir,
          cdpUrl: this.cdpUrl,
          browserBin: this.browserBin,
          headless: this.headless,
          context: null,
        });
      }
      const context = this._context;
      const page = await context.newPage();
      await page.goto('https://www.google.com/', { waitUntil: 'domcontentloaded' });

      const searchBox = page.locator('textarea[name="q"], input[name="q"]').first();
      await searchBox.waitFor({ state: 'visible', timeout: this.timeoutMs });
      await searchBox.fill(promptText);
      await page.keyboard.press('Enter');

      await page.waitForLoadState('domcontentloaded');
      await page.waitForTimeout(3000);

      const pageInfo = await page.evaluate(() => ({
        url: location.href,
        text: document.body ? document.body.innerText.slice(0, 2000) : '',
      }));

      if (pageInfo.url.includes('/sorry/') || /unusual traffic|automated requests/i.test(pageInfo.text)) {
        throw new Error('Google blocked the request with a CAPTCHA / unusual traffic page');
      }

      const text = await page.evaluate(() => {
        const allText = (el) => (el.innerText || el.textContent || '').trim();
        const candidates = Array.from(document.querySelectorAll('div, section, article, main'));
        const headingRe = /^(AI Overview|AI overview|AI Mode|AI mode|Overview)$/;

        // Find a heading element with AI label, then extract the parent block's text.
        for (const el of document.querySelectorAll('h1, h2, h3, h4, span, div')) {
          const t = allText(el);
          if (headingRe.test(t) && el.children.length === 0) {
            // Walk up to a container that holds the AI response.
            let container = el;
            for (let i = 0; i < 6; i++) {
              if (!container.parentElement) break;
              container = container.parentElement;
              const body = allText(container);
              if (body.length > t.length + 80) {
                // Strip the heading itself.
                return body.replace(t, '').replace(/\s+/g, ' ').trim();
              }
            }
          }
        }

        // Fallback: look for known AI result container classes used by Google.
        for (const sel of ['[data-tts="answers"]', '[data-ai-overview]', '.kp-blk', '.kp-dbl']) {
          const found = document.querySelector(sel);
          if (found) {
            const body = allText(found);
            if (body.length > 80) return body.slice(0, 4000);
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
      // Keep the persistent context (and Chrome window) open between turns.
    }
  }
}
