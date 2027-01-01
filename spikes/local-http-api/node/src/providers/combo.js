// One provider standing in front of an ordered list of provider/model
// steps: tiers within a single provider's suite, or several providers
// pooled behind one alias. A step fails over only before anything is sent
// or on an explicit rejection. Anything after a possible submission is
// uncertain: the step cools down and the combo stops rather than replay the
// prompt (the automatic route's no-replay rule, applied to manual choice).
// Every attempt is recorded on the result for the chat record.

import { requiresRemotePolicy } from '../providerRegistry.js';
import { Provider } from '../provider.js';
import { isLocalUrl } from '../customProviders.js';

// DNS and connection-stage failures: the request never left the machine.
const NOT_SENT = new Set(['ECONNREFUSED', 'ENOTFOUND', 'EAI_AGAIN']);
const MODEL_ID = /^[a-zA-Z0-9][a-zA-Z0-9._:/@-]{0,127}$/;

export function validateComboSteps(steps) {
  if (!Array.isArray(steps) || steps.length < 1 || steps.length > 8) {
    throw new TypeError('A combo names one to eight steps');
  }
  return Object.freeze(steps.map((step) => {
    const providerId = String(step?.providerId ?? '').trim();
    const modelId = String(step?.modelId ?? '').trim();
    if (!MODEL_ID.test(providerId) || !MODEL_ID.test(modelId) || modelId === 'auto') {
      throw new TypeError('Each step names a provider id and an explicit model id');
    }
    const options = step?.options;
    if (options !== undefined) {
      let size = 0;
      try { size = JSON.stringify(options)?.length ?? 0; } catch { size = 0; }
      if (typeof options !== 'object' || options === null || Array.isArray(options) || !size || size > 512) {
        throw new TypeError('Step options are a small plain object');
      }
    }
    return Object.freeze(options === undefined ? { providerId, modelId } : { providerId, modelId, options });
  }));
}

// Reuse the owner's named set as a restriction on automatic selection.
// A step with custom parameters is a different, unevaluated configuration.
export function libraryScope(steps) {
  const entries = validateComboSteps(steps);
  const providerId = entries[0].providerId;
  if (entries.some(step => step.providerId !== providerId || step.options !== undefined)) return null;
  return Object.freeze({ providerId, models: Object.freeze(entries.map(step => step.modelId)) });
}

function localStep(provider) {
  return Boolean(provider) && !requiresRemotePolicy(provider)
    && (provider.kind === 'mock' || isLocalUrl(provider.baseUrl));
}

export class ComboProvider extends Provider {
  constructor({ id, label = 'Combo', steps, resolve, cooldownMs = 60_000, now = Date.now }) {
    if (typeof resolve !== 'function') throw new TypeError('A combo needs a provider resolver');
    super({ id, label, kind: 'combo' });
    this.steps = validateComboSteps(steps);
    this.resolve = resolve;
    this.cooldownMs = cooldownMs;
    this.now = now;
    this.cooldowns = new Map();
  }

  // A combo is local only while every step resolves to a local worker. One
  // remote-marked or unresolvable step makes the whole combo external.
  get local() {
    return this.steps.every((step) => {
      const provider = this.resolve(step.providerId);
      return localStep(provider);
    });
  }

  async complete(sessionId, input, checkRelease) {
    const attempts = [];
    const privateContext = ['priorSummary', 'authoritativeRecord', 'identity', 'posture']
      .some(field => Object.hasOwn(input, field));
    for (const step of this.steps) {
      const key = JSON.stringify([step.providerId, step.modelId]);
      if ((this.cooldowns.get(key) ?? 0) > this.now()) {
        attempts.push({ ...step, outcome: 'cooldown' });
        continue;
      }
      if (checkRelease) await checkRelease();
      const provider = this.resolve(step.providerId);
      if (!provider || typeof provider.complete !== 'function') {
        attempts.push({ ...step, outcome: 'unavailable' });
        continue;
      }
      // Resolution can change while a previous step is in flight.
      if (privateContext && !localStep(provider)) {
        throw Object.assign(new Error('Local context cannot switch to this worker.'), { code: 'release-denied' });
      }
      try {
        const result = await provider.complete(sessionId, {
          ...input,
          modelName: step.modelId,
          ...(step.options ? { providerOptions: step.options } : {}),
        });
        if (typeof result?.text !== 'string' || !result.text.trim()) {
          throw new Error('No answer after submission');
        }
        attempts.push({ ...step, outcome: 'answered' });
        return { ...result, providerId: this.id, comboAttempts: attempts };
      } catch (err) {
        this.cooldowns.set(key, this.now() + this.cooldownMs);
        const refused = [400, 401, 403, 404, 405, 413, 415, 422, 429].includes(err?.status);
        if (!refused && !NOT_SENT.has(err?.cause?.code)) {
          // The submission may have reached the provider. Never replay it.
          attempts.push({ ...step, outcome: 'uncertain' });
          throw Object.assign(
            new Error(`Delivery through ${key} is uncertain. The prompt was not sent again.`),
            { code: 'delivery-uncertain', comboAttempts: attempts },
          );
        }
        attempts.push({ ...step, outcome: refused ? `refused-${err.status}` : 'unreachable' });
      }
    }
    throw Object.assign(new Error('No combo step could answer.'), { code: 'combo-exhausted', comboAttempts: attempts });
  }
}
