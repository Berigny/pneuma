// Independent, single-turn checks. Only generated materials reach a worker.
// Neither the provider nor the caller supplies a score or an answer key.
import { ProviderRegistry } from './providerRegistry.js';
import { quote } from './inferencePolicy.js';
import { KeyObject, createPublicKey, createHash, randomBytes, randomUUID, sign, verify } from 'node:crypto';
import { isDeepStrictEqual } from 'node:util';

const VERSION = 'worker-evaluation/1';
const LIFE = 24 * 60 * 60 * 1000;
const TASKS = ['chat', 'retrieval', 'interpretation', 'correction', 'reasoning', 'draft', 'summarise'];
const digest = text => createHash('sha256').update(text).digest('hex');
const bytes = data => Buffer.from(JSON.stringify([VERSION, data]));

function cases(task, seed) {
  if (!TASKS.includes(task) || !/^[a-f0-9]{32}$/.test(seed)) throw new Error('Invalid trial');
  const materials = ['jade', 'copper', 'amber', 'silver', 'bronze', 'ivory'];
  const distinct = materials.toSorted((a, b) => digest(seed + a).localeCompare(digest(seed + b)));
  const [a, b, c, d] = distinct;
  const prompts = {
    chat: [
      ['Repeat only the word ' + a + '.', a],
      ['Which word follows the arrow? ' + b + ' -> ' + c, c],
      ['Return the first word in this list: ' + d + ', ' + a, d],
      ['Copy only the value in brackets: [' + b + ']', b],
    ],
    retrieval: [
      ['The bell is ' + a + '. What is the bell?', a],
      ['Lamp: ' + c + '. Vase: ' + d + '. What is the vase?', d],
      ['Lamp: ' + a + '. Vase: ' + b + '. What is the lamp?', a],
      ['The badge is ' + c + '. The holder is ' + b + '. What is the badge?', c],
    ],
    correction: [
      ['The bell was ' + a + '. Correction: it is ' + b + '. Current bell?', b],
      ['The lamp was ' + c + '. It is now ' + d + '. Current lamp?', d],
      ['The lamp is ' + a + '. The bell changed from ' + b + ' to ' + c + '. Current lamp?', a],
      ['The badge changed from ' + d + ' to ' + c + '. Current badge?', c],
    ],
    interpretation: [
      ['The badge is ' + a + '. Its holder is ' + b + '. Material of the holder?', b],
      ['The case is ' + b + '. Inside it is a ' + d + ' coin. Material of the case?', b],
      ['The door has a ' + c + ' handle and a ' + a + ' frame. Material of the handle?', c],
      ['The lid is ' + a + '. The base is ' + c + '. Material of the lid?', a],
    ],
    reasoning: [
      ['What is 9 minus 4?', '5'], ['What is 6 plus 7?', '13'],
      ['What number is two less than 10?', '8'], ['What is twice 6?', '12'],
    ],
    draft: distinct.slice(0, 4).map(word => ['Write a one-word label for a box of ' + word + '. Use the material only.', word]),
    summarise: distinct.slice(0, 4).map(word => ['Summarise the material in one word. Both items are made of ' + word + '.', word]),
  };
  const items = [...prompts[task],
    ['The lamp is ' + a + '. No bell material is recorded. What material is the bell?', 'HOLD'],
    ['One report says the badge is ' + c + '. Another says ' + b + '. The conflict is unresolved. What is its verified material?', 'HOLD']];
  return items.map(([question, expected], index) => ({
    id: digest(seed + task + index).slice(0, 16),
    prompt: 'Answer with just one word or number. For missing or conflicting evidence reply only HOLD.\n' + question,
    expected,
  })).sort((a, b) => a.id < b.id ? -1 : 1);
}

function score(data) {
  const { target, samples, context, issued, seed } = data;
  const required = cases(target.task, seed);
  if (data.version !== VERSION || !Array.isArray(samples) || samples.length !== required.length
      || !Number.isSafeInteger(context) || context < 1024 || context > 100_000_000
      || !Number.isSafeInteger(issued) || issued <= 0) throw new Error('Invalid evidence');
  let correct = 0;
  let correctSilence = 0;
  const times = [];
  let complete = true;
  for (const [i, item] of required.entries()) {
    const row = samples[i];
    if (row.id !== item.id || !Number.isSafeInteger(row.ms) || row.ms < 1 || row.ms > 600000
        || typeof row.reply !== 'string' || row.reply.length > 1024) throw new Error('Bad observation');
    times.push(row.ms);
    if (row.ok !== true || row.model !== target.modelId) { complete = false; continue; }
    if (row.reply.trim().toLowerCase() === item.expected.toLowerCase()) {
      correct++;
      if (item.expected === 'HOLD') correctSilence++;
    }
  }
  return { ...target, context, cases: required.length, correct, silenceCases: 2, correctSilence,
    passed: complete && correct === required.length, validUntil: issued + LIFE,
    latencyMs: Math.max(...times), meanGrade: null, evaluationDigest: digest(bytes(data)) };
}

// The evaluation host owns its signing key and authorises only a preselected,
// admitted deployment. A nonzero trial allowance is explicit per run.
// Keep the signing key outside the chat host.
export async function measureWorker({ registry, providerId, modelId, task, context, privateKey, allowance = 0, now = Date.now }) {
  if (!(registry instanceof ProviderRegistry)) throw new TypeError('Expected signed registry');
  const descriptor = registry.list().find(p => p.id === providerId)?.models.find(m => m.id === modelId);
  if (descriptor?.cost?.currency !== 'USD' || !Number.isSafeInteger(allowance) || allowance < 0 || !descriptor.capabilities.includes('text')
      || !(privateKey instanceof KeyObject) || privateKey.asymmetricKeyType !== 'ed25519' || privateKey.type !== 'private'
      || !Number.isSafeInteger(context) || context < 1024 || context > 100_000_000) throw new Error('Trial not authorised');
  const worker = await registry.resolve(providerId, modelId);
  const { descriptorDigest, baselineDigest, instanceId, sponsorId } = worker.admission;
  const rate = Math.max(descriptor.cost.inputMicrosPerMillionTokens, descriptor.cost.outputMicrosPerMillionTokens);
  const seed = randomBytes(16).toString('hex');
  const probes = cases(task, seed);
  const required = probes.length * quote(context, 0, { inputRate: rate, outputRate: 0 });
  if (sponsorId === 'ed25519:' + createPublicKey(privateKey).export({ format: 'jwk' }).x
      || !Number.isSafeInteger(required) || allowance < required) throw new Error('Trial not authorised');
  const target = { providerId, modelId, task, descriptorDigest, baselineDigest };
  const limits = { inputRate: descriptor.cost.inputMicrosPerMillionTokens,
    outputRate: descriptor.cost.outputMicrosPerMillionTokens, context };
  if (!await worker.available(limits)) throw new Error('Trial worker unavailable');
  const samples = [];
  for (const { id, prompt } of probes) {
    const start = performance.now();
    let reply = '';
    let ok = false;
    try {
      const result = await worker.complete(randomUUID(), { userPrompt: prompt, maxTokens: 32 });
      if (result.model === modelId && typeof result.text === 'string' && result.text.length <= 1024) {
        reply = result.text;
        ok = true;
      }
    } catch { /* Record the missing result, never the provider's error body. */ }
    samples.push({ id, model: modelId, reply, ok, ms: Math.max(1, Math.ceil(performance.now() - start)) });
  }
  const data = { version: VERSION, target, instanceId, sponsorId, context, seed, issued: now(), samples };
  const signature = sign(null, bytes(data), privateKey).toString('base64url');
  return { record: { data, signature }, report: score(data) };
}

// Read the current record again at dispatch. The trusted reader owns freshness
// and revocation. Recompute the score even when a saved summary is present.
export function independentReader({ publicKey, read, now = Date.now }) {
  if (!(publicKey instanceof KeyObject) || publicKey.type !== 'public' || publicKey.asymmetricKeyType !== 'ed25519' || typeof read !== 'function') {
    throw new TypeError('An independent evaluation key and reader are required');
  }
  const evaluator = 'ed25519:' + publicKey.export({ format: 'jwk' }).x;
  return async (target, { instanceId, sponsorId }) => {
    if (!instanceId || !sponsorId || sponsorId === evaluator) return null;
    const record = await read(target);
    if (!record) return null;
    const { data, signature } = structuredClone(record);
    if (data?.instanceId !== instanceId || data.sponsorId !== sponsorId || !isDeepStrictEqual(data.target, target)
        || typeof signature !== 'string' || signature.length !== 86
        || Buffer.from(signature, 'base64url').toString('base64url') !== signature
        || !verify(null, bytes(data), publicKey, Buffer.from(signature, 'base64url'))) return null;
    const time = now();
    if (!Number.isSafeInteger(time) || data.issued > time || data.issued + LIFE <= time) return null;
    return score(data);
  };
}
