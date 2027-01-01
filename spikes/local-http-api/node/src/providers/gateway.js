// A local gateway (9Router) in front of OpenAI-compatible providers. The
// gateway binds a loopback address but its combos may forward to remote
// endpoints, so it is never a local disclosure zone and never qualifies for
// the static-local tariff carve-out. The key comes from the environment or
// the platform key custody, never from a repository file.

import { OpenAiApiProvider, discover } from './openaiApi.js';

export const GATEWAY_ALIAS = 'free-auto';
export const GATEWAY_URL = 'http://127.0.0.1:20128/v1';

export function isGatewayUrl(value) {
  try {
    const url = new URL(value);
    return url.protocol === 'http:' && !url.username && !url.password
      && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
  } catch {
    return false;
  }
}

export class GatewayProvider extends OpenAiApiProvider {
  constructor(options = {}) {
    const baseUrl = (options.baseUrl || process.env.PNEUMA_GATEWAY_URL || GATEWAY_URL).replace(/\/$/, '');
    if (!isGatewayUrl(baseUrl)) {
      throw new TypeError('The gateway must bind a loopback address without credentials in the address');
    }
    super({
      id: options.id || 'local-gateway',
      label: options.label || 'Local gateway',
      baseUrl,
      model: options.model || process.env.PNEUMA_GATEWAY_MODEL || GATEWAY_ALIAS,
      apiKey: options.apiKey ?? process.env.PNEUMA_GATEWAY_KEY ?? '',
    });
    // A combo can hide remote backends. Local-zone material never belongs
    // here until every backend behind the gateway is local.
    this.local = false;
  }

  async available(modelId, limits) {
    const row = (await discover(this)).find(model => model.id === modelId);
    if (!row) return false;
    const knownRates = [limits.inputRate, limits.outputRate].every(rate => Number.isSafeInteger(rate) && rate >= 0);
    return knownRates && row.inputRate === limits.inputRate && row.outputRate === limits.outputRate
      && row.context === limits.context;
  }
}
