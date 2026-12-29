// One-click browser provider connections (E73-T04). Each provider gets a
// persistent profile on this machine. Connect opens a visible browser so the
// person can sign in themselves; a readiness selector confirms the page is
// usable, and only a small marker file records the connection.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { chromium } from 'playwright';

export function defaultProfileRoot() {
  return process.env.PNEUMA_BROWSER_PROFILES || path.join(os.homedir(), '.pneumeral', 'browser-profiles');
}

const READY = {
  'duck-ai': {
    url: 'https://duck.ai/chat?ia=chat',
    readySelector: 'textarea[placeholder*="Ask"], textarea[name*="message"], div[contenteditable="true"]',
  },
  'google-search-ai': {
    url: 'https://www.google.com/',
    readySelector: 'textarea[name="q"], input[name="q"]',
  },
};

export class BrowserConnections {
  constructor({ root = defaultProfileRoot(), launch = null, now = () => new Date() } = {}) {
    this.root = root;
    this.launch = launch || (async (profileDir, { headless }) => chromium.launchPersistentContext(profileDir, {
      headless,
      args: ['--no-first-run', '--disable-background-networking'],
    }));
    this.now = now;
  }

  profileDir(id) {
    return path.join(this.root, id);
  }

  markerPath(id) {
    return path.join(this.profileDir(id), 'pneumeral-connection.json');
  }

  isConnected(id) {
    try {
      return JSON.parse(fs.readFileSync(this.markerPath(id), 'utf8')).connected === true;
    } catch {
      return false;
    }
  }

  status() {
    return Object.keys(READY).map((id) => ({
      id,
      connected: this.isConnected(id),
      profile: this.profileDir(id),
    }));
  }

  async connect(id, { headless = false, timeoutMs = 120000 } = {}) {
    const meta = READY[id];
    if (!meta) {
      throw new Error('provider does not support browser connection');
    }
    fs.mkdirSync(this.profileDir(id), { recursive: true });
    const context = await this.launch(this.profileDir(id), { headless });
    try {
      const page = await context.newPage();
      await page.goto(meta.url, { waitUntil: 'domcontentloaded', timeout: 45000 });
      await page.locator(meta.readySelector).first().waitFor({ state: 'visible', timeout: timeoutMs });
      fs.writeFileSync(this.markerPath(id), JSON.stringify({ connected: true, at: this.now().toISOString() }));
      return { id, connected: true };
    } finally {
      await context.close().catch(() => {});
    }
  }
}
