// Register a running local gateway (9Router) as a pinned provider for the
// chat UI. The gateway keeps its own key custody; this script reads the key
// from PNEUMA_GATEWAY_KEY, probes the combo catalog and records one remote
// definition in the provider store outside the repository. Re-running with
// the same address replaces the earlier definition.
//
//   PNEUMA_GATEWAY_KEY=... node gateway-connect.mjs
//
// Overrides: PNEUMA_GATEWAY_URL (default http://127.0.0.1:20128/v1),
// PNEUMA_GATEWAY_MODEL (default free-auto), PNEUMA_PROVIDERS_FILE.

import { fileURLToPath } from 'node:url';

import { CustomProviderStore } from './src/customProviders.js';
import { KeychainStore } from './src/keychain.js';
import { GATEWAY_ALIAS, GATEWAY_URL, isGatewayUrl } from './src/providers/gateway.js';
import { discover } from './src/providers/openaiApi.js';

export async function connectGateway({
  baseUrl = process.env.PNEUMA_GATEWAY_URL || GATEWAY_URL,
  alias = process.env.PNEUMA_GATEWAY_MODEL || GATEWAY_ALIAS,
  apiKey = process.env.PNEUMA_GATEWAY_KEY || '',
  store = new CustomProviderStore({ keychain: new KeychainStore() }),
} = {}) {
  const url = String(baseUrl).trim().replace(/\/$/, '');
  if (!isGatewayUrl(url)) {
    throw new Error('The gateway must bind a loopback address without credentials in the address');
  }
  if (!/^[a-zA-Z0-9][a-zA-Z0-9._:/@-]{0,127}$/.test(alias) || alias === 'auto') {
    throw new Error('Name one explicit combo alias from the gateway catalog');
  }
  let rows;
  try {
    rows = await discover({ baseUrl: url, apiKey });
  } catch {
    throw new Error(`No gateway answered at ${url}. Start it bound to 127.0.0.1 first.`);
  }
  if (!rows.some(row => row.id === alias)) {
    throw new Error(`The gateway catalog has no combo named "${alias}"`);
  }
  for (const def of store.list()) {
    if (def.base_url === url) store.remove(def.id);
  }
  const created = await store.add({
    label: 'Local gateway',
    base_url: url,
    model: alias,
    api_key: apiKey,
    remote: true,
  });
  return { ...created, alias, combos: rows.length };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  connectGateway()
    .then((created) => {
      console.error(`registered "${created.label}" as ${created.id} with combo ${created.alias} `
        + `(${created.combos} catalogued); the key sits in platform custody where available`);
    })
    .catch((err) => {
      console.error(`gateway connection failed: ${err.message}`);
      process.exitCode = 1;
    });
}
