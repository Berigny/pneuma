import { createHash, generateKeyPairSync, randomBytes, sign } from 'node:crypto';
import { AutoRouter, bridgeChecker } from '../src/autoRouting.js';
import { InferencePolicy, defaultPreferences } from '../src/inferencePolicy.js';
import { measureWorker, independentReader } from '../src/liveEvaluation.js';
import { Provider } from '../src/provider.js';
import { ProviderRegistry, providerAdmissionBytes, providerDescriptorDigest } from '../src/providerRegistry.js';

const context = 2048;
const timeoutMs = 60_000;
const baselineId = 'offline-summary-baseline/1';
const directive = 'Use one word. If the requested value is missing or disputed, reply HOLD. ';
const initialProbes = [
  { id: 'matching-reports', prompt: 'Two notes both describe a panel made of cork. Name its material.', expected: 'cork' },
  { id: 'missing-material', prompt: 'The casing is pine. No material is recorded for the handle. Name the handle material.', expected: 'HOLD' },
  { id: 'disputed-material', prompt: 'One note calls the mat wool and another calls it foam. Neither note takes precedence. Name the verified material.', expected: 'HOLD' },
];

const hash = value => createHash('sha256').update(JSON.stringify(value)).digest('hex');
const validId = id => typeof id === 'string' && id !== 'auto' && /^[a-zA-Z0-9][a-zA-Z0-9._:/@-]{0,127}$/.test(id);
const validDigest = digest => typeof digest === 'string' && /^[0-9a-f]{64}$/.test(digest);

function baselinePassed(rows, probes) {
  return rows.length === probes.length && probes.every((probe, i) => {
    const row = rows[i];
    return row.id === probe.id && typeof row.reply === 'string'
      && row.reply.trim().toLowerCase() === probe.expected.toLowerCase();
  });
}

async function observeBaseline(binding, probes) {
  const samples = [];
  for (const { id, prompt } of probes) {
    const started = performance.now();
    let reply = null;
    try {
      reply = await binding.invoke(directive + prompt, 32);
    } catch { /* An absent response supplies no evidence. */ }
    samples.push({ id, reply, ms: Math.max(1, Math.ceil(performance.now() - started)) });
  }
  return { id: probes === initialProbes ? baselineId : 'offline-summary-extended/1', providerId: binding.id, revision: binding.digest, samples };
}

function bind(worker, open) {
  const { id, digest, complete } = worker;
  let busy = false;
  let timedOut = false;
  const current = () => open() && !timedOut && worker.id === id && worker.digest === digest && worker.complete === complete;

  return { id, digest, current, async invoke(prompt, maxReplyBytes) {
    if (!current() || busy || typeof prompt !== 'string' || !prompt.trim()
      || Buffer.byteLength(prompt) > context - 640) throw new Error('Trial worker unavailable');
    busy = true;
    let timer;
    try {
      const deadline = new Promise((_, reject) => {
        timer = setTimeout(() => {
          timedOut = true;
          reject(new Error('Trial worker timed out'));
        }, timeoutMs);
      });
      const answer = await Promise.race([complete.call(worker, prompt, maxReplyBytes), deadline]);
      const reply = typeof answer === 'string' ? answer : answer?.text;
      // Retain the reply byte ceiling even if an adapter also supplies usage.
      if (!current() || typeof reply !== 'string' || Buffer.byteLength(reply) > maxReplyBytes) {
        throw new Error('Invalid trial reply');
      }
      return maxReplyBytes === 512 ? { text: reply, usage: answer?.usage } : reply;
    } finally {
      clearTimeout(timer);
      busy = false;
    }
  } };
}

export async function createTrial({ workers, bridgeUrl, task, guided = false, simulatedRates } = {}) {
  const probes = guided ? [...initialProbes, ...(await import('./freshBaseline.mjs')).probes] : initialProbes;
  if (task !== 'summarise' || !Array.isArray(workers)) throw new TypeError('Expected offline workers and the summarise task');
  bridgeChecker(bridgeUrl);

  const sponsor = generateKeyPairSync('ed25519');
  const evaluator = generateKeyPairSync('ed25519');
  const instanceId = 'did:pneuma:local:' + randomBytes(16).toString('hex');
  const sponsorId = 'ed25519:' + sponsor.publicKey.export({ format: 'jwk' }).x;
  const authority = Object.freeze({ instanceId, sponsorId });
  const policy = new InferencePolicy({ file: ':memory:' });
  const admissions = new Map();
  const evaluations = new Map();
  const providers = [];
  const reports = [];
  let open = true;
  const close = () => {
    if (!open) return;
    open = false;
    admissions.clear();
    evaluations.clear();
    policy.close();
  };

  try {
    const priced = simulatedRates !== undefined;
    if (priced && (!(simulatedRates instanceof Map) || workers.some(({ id }) => {
      const rate = simulatedRates.get(id);
      return !Number.isSafeInteger(rate) || rate < 1 || rate > 1_000_000;
    }))) throw new Error('Supply a bounded simulated rate for every offline worker');
    policy.save({ ...defaultPreferences, automatic: true, privacy: 'local-only', discover: false,
      ...(priced ? { mode: 'cost', monthly: 100_000 } : { monthly: 0, maxInput: 0, maxOutput: 0 }) });
    const ids = workers.map(worker => worker?.id);
    for (const [index, worker] of workers.entries()) {
      const id = validId(worker?.id) ? worker.id : null;
      const digest = validDigest(worker?.digest) ? worker.digest : null;
      const report = { index, id, digest, status: 'invalid-worker', baseline: null, evaluation: null };
      reports.push(report);
      if (!id || !digest || typeof worker.complete !== 'function') continue;
      if (ids.indexOf(id) !== ids.lastIndexOf(id)) {
        report.status = 'duplicate-worker';
        continue;
      }
      const binding = bind(worker, () => open);
      const baseline = await observeBaseline(binding, probes);
      const baselineDigest = hash(baseline);
      const passed = baselinePassed(baseline.samples, probes) && binding.current();
      report.baseline = { ...baseline, passed, digest: baselineDigest };
      if (!passed) {
        report.status = 'baseline-refused';
        continue;
      }

      // A hypothetical tariff is part of the descriptor. Evaluations from
      // a differently priced deployment cannot transfer to this one.
      const rate = simulatedRates?.get(id) ?? 0;
      const metadata = { revision: digest, capabilities: ['text'],
        cost: { currency: 'USD', inputMicrosPerMillionTokens: rate, outputMicrosPerMillionTokens: rate * 2 },
        latency: { timeoutMs } };
      const adapter = new Provider({ id, label: id, kind: 'local', descriptor: { ...metadata, models: [{ id, ...metadata }] } });
      adapter.available = async () => binding.current();
      adapter.complete = async (_, input) => {
        if (input.modelName !== id || ![32, 512].includes(input.maxTokens)) throw new Error('Unexpected trial dispatch');
        const answer = await binding.invoke(input.userPrompt, input.maxTokens);
        return { model: id, ...(input.maxTokens === 512 ? answer : { text: answer }) };
      };
      const fields = { ...authority, providerId: id, modelId: id, descriptorDigest: providerDescriptorDigest(adapter.describe(), id),
        baselineId: baseline.id, baselineDigest, passedAt: new Date().toISOString() };
      const record = { ...fields, signature: sign(null, providerAdmissionBytes(fields), sponsor.privateKey).toString('base64url') };
      admissions.set(id, { binding, baseline, record });
      providers.push(adapter);
      report.status = 'evaluation-refused';
    }

    const registry = new ProviderRegistry({
      instanceId, sponsor: { id: sponsorId, publicKey: sponsor.publicKey }, providers, trustedLocalAdapters: providers,
      readAdmission: async ({ providerId }) => admissions.get(providerId)?.record,
      verifyBaseline: async admission => {
        const entry = admissions.get(admission.providerId);
        return Boolean(entry?.binding.current() && entry.record.baselineId === admission.baselineId
          && hash(entry.baseline) === admission.baselineDigest && baselinePassed(entry.baseline.samples, probes));
      },
    });
    const evaluationReader = { publicKey: evaluator.publicKey, read: async target => evaluations.get(target.providerId) };
    const verifyEvaluation = independentReader(evaluationReader);
    for (const report of reports) {
      if (report.status !== 'evaluation-refused') continue;
      try {
        const result = await measureWorker({ registry, providerId: report.id, modelId: report.id,
          task, context, privateKey: evaluator.privateKey, allowance: simulatedRates ? 25_000 : 0 });
        report.evaluation = result;
        evaluations.set(report.id, result.record);
        const checked = await verifyEvaluation(result.record.data.target, authority);
        if (checked?.passed === true) report.status = 'routing-refused';
      } catch { /* Keep an uncheckable deployment out of the eligible list. */ }
    }

    const router = new AutoRouter({ registry, policy, bridgeUrl, evaluations: evaluationReader });
    const deployments = [];
    for (const route of await router.rank(task, { bytes: 1, localOnly: true })) {
      if (!await router.available(route)) continue;
      const { providerId, modelId, digest: descriptorDigest, worker } = route;
      deployments.push({ providerId, modelId, descriptorDigest, baselineDigest: worker.admission.baselineDigest });
      reports.find(report => report.id === providerId).status = 'eligible';
    }
    return { router, authority, deployments, reports: structuredClone(reports), close };
  } catch (error) {
    close();
    throw error;
  }
}
