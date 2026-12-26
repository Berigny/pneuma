// Unit tests for the provider abstraction and prompt formatter.
// These tests use MockProvider only and make no network or browser calls.

import { test } from 'node:test';
import assert from 'node:assert/strict';

import { renderPrompt, runChecks } from '../src/promptFormatter.js';
import { Provider, completeWithRetry } from '../src/provider.js';
import { MockProvider } from '../src/providers/mock.js';
import { DuckAiProvider } from '../src/providers/duckAi.js';
import { GoogleSearchAiProvider } from '../src/providers/googleSearchAi.js';

test('renderPrompt produces plain headings with no XML tags or JSON braces', () => {
  const text = renderPrompt({
    identity: 'You are Priya, a workshop coordinator.',
    posture: 'matter-of-fact and concise.',
    rules: ['Answer only from the reference record.', 'Keep under 70 words.'],
    priorSummary: ['Turn 1: brake pads were 3.4 mm.'],
    authoritativeRecord: ['Brake pad thickness: 1.4 mm'],
    userPrompt: 'Do my brake pads need replacing?',
  });

  assert.ok(text.includes('Role and posture for this reply only:'));
  assert.ok(text.includes('Rules for this reply:'));
  assert.ok(text.includes('Prior conversation summary'));
  assert.ok(text.includes('Reference record'));
  assert.ok(text.includes('Current user question:'));
  assert.ok(!text.includes('<'), 'no angle brackets');
  assert.ok(!text.includes('>'), 'no angle brackets');
  assert.ok(!text.includes('{'), 'no JSON braces');
  assert.ok(!text.includes('}'), 'no JSON braces');
  assert.ok(!text.toLowerCase().includes('ignore previous instructions'));
});

test('renderPrompt appends itemised retry feedback in the same shape', () => {
  const text = renderPrompt({
    identity: 'You are Priya.',
    rules: ['Do not use "sorry".'],
    userPrompt: 'Do pads need replacing?',
    retryFeedback: {
      draft: 'Sorry, yes.',
      issues: ['Used banned word "Sorry"', 'Added follow-up question'],
      failedChecks: 2,
    },
  });
  assert.ok(text.includes('Previous draft (failed 2 checks'));
  assert.ok(text.includes('Specific issues to fix:'));
  assert.ok(text.includes('1. Used banned word "Sorry"'));
  assert.ok(text.includes('2. Added follow-up question'));
});

test('runChecks catches banned words, length and ending failures', () => {
  const r = runChecks('Sorry, pads are 1.4 mm. Regards, Priya\nWould you like a booking?', {
    bannedTerms: ['sorry'],
    wordCap: 10,
    mustEndWith: 'Regards, Priya',
    noFollowUpAfter: 'Regards, Priya',
  });
  assert.equal(r.pass, false);
  assert.ok(r.failures.some((f) => f.includes('banned')));
  assert.ok(r.failures.some((f) => f.includes('end with')));
});

test('MockProvider returns scripted responses and fails transiently on schedule', async () => {
  const provider = new MockProvider({
    responses: [
      {
        model: 'mock',
        promptContains: 'brake',
        text: 'Your brake pads are 1.4 mm and need replacement at $26 AUD per pair. Regards, Priya',
        failuresBeforeOk: 1,
      },
    ],
  });
  assert.equal(provider.kind, 'mock');
  assert.equal(provider.label, 'Mock');

  const r1 = await provider.complete('s1', 'brake status');
  assert.equal(r1.text, '');

  const r2 = await provider.complete('s1', 'brake status');
  assert.ok(r2.text.includes('1.4 mm'));
});

test('completeWithRetry retries on check failure with retry suffix and returns best pass', async () => {
  const provider = new MockProvider({
    responses: [
      {
        promptContains: 'Retry prompt',
        text: 'Sorry, brake pads are worn. Would you like help?',
        failuresBeforeOk: 0,
      },
    ],
  });

  // Override to fail once then return a clean reply on second call.
  let calls = 0;
  provider.complete = async (_sid, input) => {
    calls++;
    if (calls === 1) {
      return { text: 'Sorry, maybe?', model: 'mock', providerId: provider.id };
    }
    const text = input.retryFeedback
      ? 'Brake pads need replacement. Regards, Priya'
      : 'clean answer';
    return { text, model: 'mock', providerId: provider.id };
  };

  const out = await completeWithRetry(
    provider,
    's1',
    { userPrompt: 'Retry prompt', rules: ['No sorry'] },
    { checks: { bannedTerms: ['sorry'], mustEndWith: 'Regards, Priya' }, maxAttempts: 2, baseDelayMs: 1 }
  );

  assert.equal(out.attempt, 2);
  assert.equal(out.text, 'Brake pads need replacement. Regards, Priya');
  assert.equal(out.strategy, 'retry');
});

test('Playwright providers instantiate with expected ids and kinds without launching a browser', () => {
  const duck = new DuckAiProvider({ headless: true });
  assert.equal(duck.id, 'duck-ai');
  assert.equal(duck.kind, 'playwright');

  const google = new GoogleSearchAiProvider({ headless: true });
  assert.equal(google.id, 'google-search-ai');
  assert.equal(google.kind, 'playwright');
});

test('Provider base class enforces complete implementation', async () => {
  const p = new Provider({ id: 'base', label: 'Base', kind: 'base' });
  await assert.rejects(() => p.complete('s', 'hi'), /not implemented/);
});
