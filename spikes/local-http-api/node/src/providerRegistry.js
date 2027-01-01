// Registry configuration and evidence readers belong to the trusted host.
// Provider adapters expose a descriptor and the same complete call as before.

import { createHash, KeyObject, verify } from 'node:crypto';

export const GATEWAY_PORT = '20128';

function loopbackPort(value) {
  try {
    const url = new URL(value);
    if (!['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)
        || !['http:', 'https:'].includes(url.protocol)) return null;
    return url.port || (url.protocol === 'https:' ? '443' : '80');
  } catch {
    return null;
  }
}

// A forwarding adapter stays remote through wrappers and host-local pins.
// An unmarked adapter on a known gateway listener is remote as well.
export function requiresRemotePolicy(adapter) {
  const seen = new Set();
  for (let current = adapter; current; current = current.inner) {
    if (seen.has(current) || current.remote === true || current.local === false) return true;
    seen.add(current);
    const port = loopbackPort(current.baseUrl);
    if (port !== null && (port === GATEWAY_PORT || port === loopbackPort(process.env.PNEUMA_GATEWAY_URL))) {
      return true;
    }
  }
  return false;
}

function string(value, field) {
  if (typeof value !== 'string' || !value || value !== value.trim()) {
    throw new TypeError(`Invalid ${field}`);
  }
  return value;
}

function digest(value, field) {
  if (typeof value !== 'string' || !/^[0-9a-f]{64}$/.test(value)) {
    throw new TypeError(`Invalid ${field}`);
  }
  return value;
}

function integer(value, field, minimum) {
  if (!Number.isSafeInteger(value) || value < minimum) {
    throw new TypeError(`Invalid ${field}`);
  }
  return value;
}

function metadata({ revision, capabilities, cost, latency }) {
  if (!Array.isArray(capabilities)) throw new TypeError('Invalid capabilities');
  // Use lexical order for the capability set and fixed field order for signing.
  const sorted = [...new Set(Array.from(capabilities, (value) => string(value, 'capability')))].sort();
  return {
    revision: digest(revision, 'deployment revision'),
    capabilities: Object.freeze(sorted),
    // A null quote means the cost is unknown.
    cost: cost === null ? null : Object.freeze({
      currency: string(cost.currency, 'cost currency'),
      inputMicrosPerMillionTokens: integer(cost.inputMicrosPerMillionTokens, 'input cost', 0),
      outputMicrosPerMillionTokens: integer(cost.outputMicrosPerMillionTokens, 'output cost', 0),
    }),
    latency: Object.freeze({ timeoutMs: integer(latency.timeoutMs, 'timeout', 1) }),
  };
}

function byId(a, b) {
  if (a.id === b.id) return 0;
  return a.id < b.id ? -1 : 1;
}

function describe(raw) {
  if (!Array.isArray(raw?.models) || raw.models.length === 0) {
    throw new TypeError('Provider requires model descriptors');
  }
  const models = Array.from(raw.models, (model) => Object.freeze({
    id: string(model.id, 'model id'),
    ...metadata(model),
  })).sort(byId);
  if (new Set(models.map((model) => model.id)).size !== models.length) {
    throw new TypeError('Duplicate model id');
  }
  return Object.freeze({
    id: string(raw.id, 'provider id'),
    label: string(raw.label, 'provider label'),
    kind: string(raw.kind, 'provider kind'),
    ...metadata(raw),
    models: Object.freeze(models),
  });
}

// An admission covers provider metadata and exactly one model. Registering
// another model does not transfer admission or change an existing model's pin.
export function providerDescriptorDigest(raw, modelId) {
  const { models, ...provider } = describe(raw);
  const model = models.find(({ id }) => id === modelId);
  if (!model) throw new TypeError('Unknown model in provider descriptor');
  return createHash('sha256').update(JSON.stringify({ provider, model })).digest('hex');
}

function admissionFields(record) {
  const passedAt = string(record.passedAt, 'baseline pass time');
  const date = new Date(passedAt);
  if (Number.isNaN(date.getTime())
    || ![date.toISOString(), date.toISOString().replace(/\.000Z$/, 'Z')].includes(passedAt)) {
    throw new TypeError('Invalid baseline pass time');
  }
  return Object.freeze({
    instanceId: string(record.instanceId, 'instance id'),
    sponsorId: string(record.sponsorId, 'sponsor id'),
    providerId: string(record.providerId, 'provider id'),
    modelId: string(record.modelId, 'model id'),
    descriptorDigest: digest(record.descriptorDigest, 'provider descriptor digest'),
    baselineId: string(record.baselineId, 'baseline id'),
    baselineDigest: digest(record.baselineDigest, 'baseline evidence digest'),
    passedAt,
  });
}

export function providerAdmissionBytes(record) {
  // This tag separates signing domains. The host supplies record custody.
  return Buffer.from(JSON.stringify(['pneuma-provider-admission/0', admissionFields(record)]));
}

function refusal(code) {
  return Object.assign(new Error(`Provider admission refused (${code})`), { code });
}

export class ProviderRegistry {
  #entries = new Map();
  #descriptors;
  #instanceId;
  #sponsorId;
  #publicKey;
  #readAdmission;
  #verifyBaseline;

  // readAdmission(target) loads the current record from trusted custody.
  // verifyBaseline(admission) checks the actual passing evidence and current
  // deployment binding for the signed fields, returning true only if verified.
  constructor({ providers, instanceId, sponsor, readAdmission, verifyBaseline, trustedLocalAdapters = [] }) {
    this.#instanceId = string(instanceId, 'instance id');
    this.#sponsorId = string(sponsor.id, 'sponsor id');
    if (!(sponsor.publicKey instanceof KeyObject)
      || sponsor.publicKey.type !== 'public' || sponsor.publicKey.asymmetricKeyType !== 'ed25519') {
      throw new TypeError('Expected a pinned Ed25519 sponsor public key');
    }
    // The identity record names the vault's key using its evidence/0
    // public representation. A separate host label cannot replace that pin.
    const publicKey = sponsor.publicKey;
    if (this.#sponsorId !== 'ed25519:' + publicKey.export({ format: 'jwk' }).x) {
      throw new TypeError('Sponsor identifier does not match the pinned key');
    }
    this.#publicKey = publicKey;
    if (typeof readAdmission !== 'function' || typeof verifyBaseline !== 'function') {
      throw new TypeError('Expected trusted admission and baseline readers');
    }
    this.#readAdmission = readAdmission;
    this.#verifyBaseline = verifyBaseline;
    for (const provider of providers) {
      const descriptor = describe(provider.describe());
      if (typeof provider.complete !== 'function') throw new TypeError('Invalid provider interface');
      if (this.#entries.has(descriptor.id)) throw new TypeError('Duplicate provider id');
      // The host pins a particular adapter and descriptor independently
      // of any disclosure rule or selection. Unclassified workers are remote.
      const remote = requiresRemotePolicy(provider);
      this.#entries.set(descriptor.id, { provider, descriptor, complete: provider.complete,
        available: provider.available, baseUrl: provider.baseUrl, remote,
        local: !remote && trustedLocalAdapters.includes(provider) });
    }
    this.#descriptors = Object.freeze([...this.#entries.values()].map((entry) => entry.descriptor).sort(byId));
  }

  // Inventory only. Availability for work must be checked with resolve().
  list() {
    return this.#descriptors;
  }

  async resolve(providerId, modelId) {
    const entry = this.#entries.get(providerId);
    if (!entry) throw refusal('unknown-provider');
    const { provider, descriptor, complete } = entry;
    if (!descriptor.models.some(({ id }) => id === modelId)) throw refusal('unknown-model');
    const expectedDigest = providerDescriptorDigest(descriptor, modelId);
    const target = Object.freeze({ instanceId: this.#instanceId, providerId, modelId });

    const assertCurrent = () => {
      let currentDigest;
      try {
        currentDigest = providerDescriptorDigest(provider.describe(), modelId);
      } catch {
        throw refusal('provider-changed');
      }
      if (currentDigest !== expectedDigest || complete !== provider.complete
          || entry.baseUrl !== provider.baseUrl || entry.available !== provider.available
          || entry.remote !== requiresRemotePolicy(provider)) {
        throw refusal('provider-changed');
      }
    };

    assertCurrent();
    const admission = await this.#check(target, expectedDigest);
    assertCurrent();
    const pinned = providerAdmissionBytes(admission);
    return Object.freeze({
      id: descriptor.id, label: descriptor.label, kind: descriptor.kind, modelId, admission,
      local: entry.local,
      available: async limits => {
        assertCurrent();
        const ready = entry.available
          ? await entry.available.call(provider, modelId, entry.remote ? { ...limits, catalog: true } : limits)
          : descriptor.kind === 'mock';
        assertCurrent();
        return ready === true;
      },
      complete: async (sessionId, input, beforeDispatch) => {
        const state = typeof input === 'string' ? { userPrompt: input } : { ...input };
        assertCurrent();
        const current = await this.#check(target, expectedDigest);
        if (!pinned.equals(providerAdmissionBytes(current))) throw refusal('admission-changed');
        if (beforeDispatch) await beforeDispatch();
        assertCurrent();
        return complete.call(provider, sessionId, { ...state, model: modelId, modelName: modelId });
      },
    });
  }

  async #check(target, expectedDigest) {
    let record;
    try {
      record = await this.#readAdmission(target);
    } catch {
      throw refusal('uncheckable-admission');
    }
    if (record == null) throw refusal('missing-admission');

    let admission;
    let signature;
    try {
      admission = admissionFields(record);
      const encoded = string(record.signature, 'admission signature');
      signature = Buffer.from(encoded, 'base64url');
      if (signature.length !== 64 || signature.toString('base64url') !== encoded) {
        throw new TypeError('Invalid admission signature');
      }
    } catch {
      throw refusal('invalid-admission');
    }
    if (admission.instanceId !== target.instanceId || admission.sponsorId !== this.#sponsorId
      || admission.providerId !== target.providerId || admission.modelId !== target.modelId
      || admission.descriptorDigest !== expectedDigest) {
      throw refusal('admission-mismatch');
    }
    if (!verify(null, providerAdmissionBytes(admission), this.#publicKey, signature)) {
      throw refusal('bad-admission-signature');
    }

    let verified;
    try {
      verified = await this.#verifyBaseline(admission);
    } catch {
      throw refusal('uncheckable-baseline');
    }
    if (verified !== true) throw refusal('unverified-baseline');
    return admission;
  }
}
