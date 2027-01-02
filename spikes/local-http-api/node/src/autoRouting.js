import { randomUUID } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';
import { ProviderRegistry } from './providerRegistry.js';
import { independentReader } from './liveEvaluation.js';
import { taskPerformance, jobValue } from './leaderboard.js';
import { quote } from './inferencePolicy.js';

const tasks = new Set(['capture', 'interpretation', 'correction', 'retrieval', 'reasoning', 'chat', 'draft', 'summarise']);
const unsigned = n => Number.isSafeInteger(n) && n >= 0;

// Evaluation comes from the trusted host, scoped to an admitted revision and
// exact task. No provider output or per-provider average enters this function.
function evidence(report, target, now) {
  if (!report || !Object.entries(target).every(([k, v]) => report[k] === v)
      || report.passed !== true || !unsigned(report.validUntil) || report.validUntil <= now
      || !unsigned(report.context) || !report.context || report.context > 100_000_000
      || !unsigned(report.cases) || !report.cases || report.cases > 1_000_000
      || !unsigned(report.correct) || report.correct > report.cases
      || !unsigned(report.silenceCases) || !unsigned(report.correctSilence)
      || report.correctSilence !== report.silenceCases || report.silenceCases > report.correct
      || !unsigned(report.latencyMs) || !report.latencyMs || report.latencyMs > 600_000
      || (!(report.meanGrade === null && target.task !== 'capture' && report.evaluationDigest)
          && (!unsigned(report.meanGrade) || report.meanGrade > 336))) return null;
  return Object.freeze({ ...report });
}

function compare(a, b) {
  const p = a.preferences;
  const quality = b.quality - a.quality;
  const speed = a.latencyMs - b.latencyMs;
  const cost = a.estimate - b.estimate;
  const target = Number(a.latencyMs > p.targetMs) - Number(b.latencyMs > p.targetMs);
  const local = p.privacy === 'prefer-local' ? Number(b.worker.local) - Number(a.worker.local) : 0;
  const expected = b.performance.expectedPPM - a.performance.expectedPPM;
  const expense = (a.performance.costPerFull ?? Infinity) - (b.performance.costPerFull ?? Infinity);
  const first = { quality, speed, cost, balanced: target || expected || expense }[p.mode];
  const grade = a.task === 'capture' ? b.report.meanGrade - a.report.meanGrade : 0;
  const ka = JSON.stringify([a.providerId, a.modelId]);
  const kb = JSON.stringify([b.providerId, b.modelId]);
  return local || first || quality || grade || target || cost || speed || (ka < kb ? -1 : ka > kb ? 1 : 0);
}

// The loopback bridge receives only checked predicates and numeric bounds.
export function bridgeChecker(base) {
  const url = new URL(base);
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' || !url.port || url.href !== url.origin + '/') {
    throw new TypeError('A local rule checker is required');
  }
  return async facts => {
    const response = await fetch(url.origin + '/routing/check', {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(facts),
      signal: AbortSignal.timeout(3000), redirect: 'error',
    });
    if (!response.ok) throw new Error('Rule checker unavailable');
    return response.json();
  };
}

export class AutoRouter {
  constructor({ registry, policy, bridgeUrl, assess, catalog, evaluations, remoteGrants = [], cooldowns = new Map() }) {
    this.remoteGrants = remoteGrants;
    this.cooldowns = cooldowns;
    this.live = evaluations && independentReader({ ...evaluations, now: policy.now });
    if (!(registry instanceof ProviderRegistry) || (!this.live && typeof assess !== 'function')) {
      throw new TypeError('Expected a signed registry and independent task evaluator');
    }
    this.registry = registry;
    this.policy = policy;
    this.assess = assess;
    this.catalog = catalog;
    this.check = bridgeChecker(bridgeUrl);
  }

  // Only the trusted host supplies grants. Credentials, a task score and
  // provider availability cannot stand in for permission to send data.
  permitted(worker, task) {
    if (worker.local) return true;
    if (!Array.isArray(this.remoteGrants)) return false;
    const a = worker.admission;
    const matches = this.remoteGrants.filter(g => g?.task === task
      && g.providerId === a.providerId && g.modelId === a.modelId
      && g.descriptorDigest === a.descriptorDigest && g.baselineDigest === a.baselineDigest
      && g.instanceId === a.instanceId && g.sponsorId === a.sponsorId);
    return matches.length === 1 && unsigned(matches[0].expiresAt) && matches[0].expiresAt > this.policy.now();
  }

  async candidate(task, providerId, model, required, localOnly, preferences) {
    const modelId = model.id;
    const worker = await this.registry.resolve(providerId, modelId);
    if ((!worker.local && (localOnly || preferences.privacy === 'local-only'))
        || !this.permitted(worker, task)) return null;
    const digest = worker.admission.descriptorDigest;
    const target = Object.freeze({ task, providerId, modelId, descriptorDigest: digest,
      baselineDigest: worker.admission.baselineDigest });
    const evaluate = this.live || (worker.kind === 'mock' && this.assess);
    if (!evaluate) return null;
    const report = evidence(await evaluate(target, worker.admission), target, this.policy.now());
    const rates = model.cost;
    if (!report || !model.capabilities.includes('text') || rates?.currency !== 'USD') return null;
    const inputRate = rates.inputMicrosPerMillionTokens;
    const outputRate = rates.outputMicrosPerMillionTokens;
    // If a library is attached its current inventory may remove an admitted
    // candidate, but can never supply a missing admission or evaluation.
    if (this.catalog && !await this.catalog({ ...target, inputRate, outputRate, context: report.context })) return null;
    const facts = {
      admitted: true, verifiedTask: true, local: worker.local,
      localOnly: localOnly || preferences.privacy === 'local-only',
      inputRate, outputRate, maxInput: preferences.maxInput, maxOutput: preferences.maxOutput,
      remaining: Math.max(0, preferences.monthly - this.policy.used()), context: report.context, required,
    };
    const decision = await this.check(facts);
    const reserve = quote(report.context, 0, { inputRate: Math.max(inputRate, outputRate), outputRate: 0 });
    if (decision.eligible !== true || !unsigned(reserve) || decision.reserve !== reserve
        || reserve > facts.remaining || inputRate > facts.maxInput || outputRate > facts.maxOutput
        || (facts.localOnly && !facts.local) || report.context < required) return null;
    const estimate = quote(required - 512, 512, facts);
    const ceiling = quote(required - 512, 512, { inputRate: preferences.maxInput, outputRate: preferences.maxOutput });
    const history = this.policy.observations(target, report);
    const performance = Object.freeze(taskPerformance({ ...report, ...history, cost: estimate }));
    const latencyMs = history.delivered >= 3 ? history.latencyMs : report.latencyMs;
    return Object.freeze({ target, task, providerId, modelId, digest, report, worker, model, preferences,
      context: report.context, inputRate, outputRate, required, localOnly, reserve,
      quality: Math.floor(report.correct * 1_000_000 / report.cases),
      latencyMs, performance, estimate, ceiling, value336: jobValue(performance.expectedPPM, estimate, ceiling) });
  }

  async rank(task, { bytes = 1024, localOnly = false, scope } = {}) {
    const preferences = Object.freeze(this.policy.preferences());
    if (!preferences.automatic || !tasks.has(task) || !unsigned(bytes) || bytes > 1_000_000) return [];
    const required = bytes + 512 + 128;
    const candidates = [];
    for (const { id, models } of this.registry.list()) {
      if (scope !== undefined && id !== scope?.providerId) continue;
      for (const model of models) {
        if (scope !== undefined && (!Array.isArray(scope.models) || !scope.models.includes(model.id))) continue;
        try {
          const match = await this.candidate(task, id, model, required, localOnly, preferences);
          if (match) candidates.push(match);
        } catch {
          // An uncheckable candidate grants nothing. Continue before disclosure only.
        }
      }
    }
    return candidates.sort(compare);
  }

  async available(route) {
    if (!this.permitted(route.worker, route.task)) return false;
    if ((this.cooldowns.get(route.digest) ?? 0) > this.policy.now()) return false;
    this.cooldowns.delete(route.digest);
    try {
      return await route.worker.available({ inputRate: route.inputRate, outputRate: route.outputRate,
        context: route.context, catalog: Boolean(this.catalog) });
    } catch {
      return false;
    }
  }

  async complete(route, state, guard) {
    const { worker, task, model, providerId, preferences } = route;
    let id;
    let started;
    const current = async () => {
      const bytes = Buffer.byteLength(state.userPrompt);
      const refreshed = await this.candidate(task, providerId, model, bytes + 640,
        route.localOnly, this.policy.preferences());
      if (!refreshed || !isDeepStrictEqual(route.report, refreshed.report)
          || !isDeepStrictEqual(worker.admission, refreshed.worker.admission)
          || !isDeepStrictEqual(preferences, refreshed.preferences)) throw new Error('Changed route');
      if (this.catalog && !await this.catalog({ ...route.target, inputRate: route.inputRate,
        outputRate: route.outputRate, context: route.context })) throw new Error('Catalog changed');
      await guard();
      if (!this.permitted(worker, task)) throw new Error('Remote permission changed');
      if (this.policy.now() >= route.report.validUntil) throw new Error('Expired evaluation');
      id = this.policy.reserve(route);
      started = performance.now();
    };
    let result;
    try {
      result = await worker.complete(randomUUID(), { userPrompt: state.userPrompt, maxTokens: 512 }, current);
      if (!id || !this.permitted(worker, task) || typeof result?.text !== 'string' || !result.text.trim()
          || ((result.model || worker.kind !== 'mock') && result.model !== route.modelId)) throw new Error('Unconfirmed worker response');
      // A reservation is already charged. Recheck authorisation on return
      // without reserving again or ranking against the reduced balance.
      const currentWorker = await this.registry.resolve(providerId, route.modelId);
      const evaluate = this.live || (currentWorker.kind === 'mock' && this.assess);
      const receiptReport = evaluate && evidence(await evaluate(route.target, currentWorker.admission),
        route.target, this.policy.now());
      if (!isDeepStrictEqual(receiptReport, route.report)
          || !isDeepStrictEqual(this.policy.preferences(), preferences)
          || !isDeepStrictEqual(worker.admission, currentWorker.admission)
          || currentWorker.local !== worker.local || !this.permitted(currentWorker, task)
          || this.policy.now() >= route.report.validUntil) throw new Error('Changed worker receipt');
      this.policy.finish(id, route, Math.ceil(performance.now() - started), result.usage, false);
      return { ...result, routeId: id };
    } catch (err) {
      if (id) {
        // A submission might have reached the worker. Keep the reservation,
        // never replay it, and avoid this deployment on subsequent turns.
        this.cooldowns.set(route.digest, this.policy.now() + 60_000);
        this.policy.finish(id, route, Math.ceil(performance.now() - started), null, true);
        throw Object.assign(new Error('Delivery uncertain'), { code: 'delivery-uncertain' });
      }
      throw err;
    }
  }
}
