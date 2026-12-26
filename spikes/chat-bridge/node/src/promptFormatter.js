// Plain-heading prompt formatter for web LLM interfaces that filter markup.
// Canonical state stays separate in code; only the rendered string crosses
// the adapter boundary.

function asList(lines) {
  if (!lines || (Array.isArray(lines) && lines.length === 0)) return [];
  const items = Array.isArray(lines) ? lines : [lines];
  return items.map((l) => `- ${String(l).trim()}`).filter((s) => s.length > 2);
}

export function renderPrompt(state) {
  if (!state || typeof state !== 'object') {
    throw new Error('prompt state must be an object');
  }
  const userPrompt = String(state.userPrompt || state.prompt || '').trim();
  if (!userPrompt) {
    throw new Error('userPrompt is required');
  }

  const sections = [];

  if (state.identity || state.posture) {
    const lines = ['Role and posture for this reply only:'];
    if (state.identity) lines.push(String(state.identity).trim());
    if (state.posture) lines.push(`Posture: ${String(state.posture).trim()}`);
    sections.push(lines.join('\n'));
  }

  if (state.rules && (Array.isArray(state.rules) ? state.rules.length : true)) {
    const ruleLines = asList(state.rules);
    if (ruleLines.length) {
      sections.push(['Rules for this reply:', ...ruleLines].join('\n'));
    }
  }

  if (state.priorSummary) {
    const items = asList(state.priorSummary);
    if (items.length) {
      sections.push(
        ['Prior conversation summary (historical context only — may be outdated):', ...items].join('\n')
      );
    }
  }

  if (state.authoritativeRecord) {
    const items = asList(state.authoritativeRecord);
    if (items.length) {
      sections.push(
        ['Reference record (current authoritative facts — use only this for factual answers):', ...items].join(
          '\n'
        )
      );
    }
  }

  sections.push(['Current user question:', userPrompt].join('\n'));

  if (state.retryFeedback && state.retryFeedback.issues && state.retryFeedback.issues.length) {
    const fb = state.retryFeedback;
    const lines = [
      `Previous draft (failed ${fb.failedChecks || fb.issues.length} checks — revise to fix every listed issue without dropping what already passed):`,
      String(fb.draft || '').trim(),
      'Specific issues to fix:',
      ...fb.issues.map((issue, i) => `${i + 1}. ${String(issue).trim()}`),
    ];
    sections.push(lines.join('\n'));
  }

  return sections.join('\n\n');
}

// Deterministic checks that run on the cleaned reply text before returning.
export function runChecks(text, checks = {}) {
  const lower = text.toLowerCase();
  const failures = [];

  if (checks.requiredTerms) {
    for (const term of checks.requiredTerms) {
      if (!lower.includes(term.toLowerCase())) {
        failures.push(`missing required term "${term}"`);
      }
    }
  }

  if (checks.bannedTerms) {
    for (const term of checks.bannedTerms) {
      if (lower.includes(term.toLowerCase())) {
        failures.push(`used banned word "${term}"`);
      }
    }
  }

  if (checks.wordCap) {
    const words = text.split(/\s+/).filter(Boolean).length;
    if (words > checks.wordCap) {
      failures.push(`word count ${words} exceeds cap ${checks.wordCap}`);
    }
  }

  if (checks.mustEndWith) {
    const trimmed = text.trimEnd();
    if (!trimmed.endsWith(checks.mustEndWith)) {
      failures.push(`does not end with "${checks.mustEndWith}"`);
    }
  }

  if (checks.noFollowUpAfter) {
    const idx = text.lastIndexOf(checks.noFollowUpAfter);
    if (idx >= 0) {
      const tail = text.slice(idx + checks.noFollowUpAfter.length).trim();
      if (tail && tail !== checks.mustEndWith) {
        failures.push(`appended text after "${checks.noFollowUpAfter}"`);
      }
    }
  }

  if (checks.maxOccurrences) {
    for (const [term, max] of Object.entries(checks.maxOccurrences)) {
      const matches = lower.split(term.toLowerCase()).length - 1;
      if (matches > max) {
        failures.push(`"${term}" appears ${matches} times, allowed ${max}`);
      }
    }
  }

  return { pass: failures.length === 0, failures };
}
