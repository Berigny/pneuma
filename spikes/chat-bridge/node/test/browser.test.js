// Optional browser tests for Playwright providers. Not run by `npm test`.
// Run with: npm run test:browser
// These tests reach real online services and can fail due to CAPTCHA,
// rate limits or UI changes. Use only synthetic prompts.

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { DuckAiProvider } from '../src/providers/duckAi.js';
import { GoogleSearchAiProvider } from '../src/providers/googleSearchAi.js';

const RUN = process.env.PNEUMA_RUN_BROWSER_TESTS === '1';
const timeout = { timeout: 60000 };

test('Duck.ai provider returns a non-empty reply', RUN ? timeout : { skip: 'set PNEUMA_RUN_BROWSER_TESTS=1' }, async () => {
  const provider = new DuckAiProvider({ headless: true, timeoutMs: 45000 });
  const result = await provider.complete('browser-test-1', {
    userPrompt: 'What is 2 plus 2? Answer in one word.',
    rules: ['Answer in one word only.'],
  });
  assert.ok(result.text.length > 0);
  assert.ok(result.text.length < 200);
});

test('Google Search AI provider returns text when an AI Overview is present', RUN ? timeout : { skip: 'set PNEUMA_RUN_BROWSER_TESTS=1' }, async () => {
  const provider = new GoogleSearchAiProvider({ headless: true, timeoutMs: 45000 });
  const result = await provider.complete('browser-test-2', {
    userPrompt: 'best lightweight commuter bike chain maintenance tips',
  });
  assert.ok(result.text.length > 0);
});
