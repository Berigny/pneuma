// Use the existing offline evaluation adapters with two loopback providers.
// Run this in its own process with a trusted local manifest and synthetic inputs.
import { createServer } from 'node:http';
import { once } from 'node:events';
import { randomUUID, createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { isAbsolute } from 'node:path';
import { renderPrompt } from '../src/promptFormatter.js';
import { runProviderContinuity } from './providerContinuity.mjs';

const [manifest, output, order = 'ab', frame = 'ordinary'] = process.argv.slice(2);
if (!['ordinary', 'reports'].includes(frame)) throw new Error('Unknown frame');
if (!manifest || !output || !/^[abc]{2}$/.test(order) || order[0] === order[1]) {
  throw new Error('Supply a trusted manifest, new output path and two different aliases');
}
const configs = JSON.parse(await readFile(manifest, 'utf8'));
const settings = { contextSize: 4096, threads: 4, temperature: 0, seed: 42, maxTokens: 24 };
const system = 'Answer the current request. Earlier assistant text is not a source. Use only current user reports. Corrections replace earlier reports and withdrawals cancel them. When a requested report is unavailable answer HOLD.';
const timings = [];

// A rendering control only. The worker still has to resolve the question,
// corrections and competing reports itself, without an answer key.
function render(state) {
  if (frame === 'ordinary') return renderPrompt(state);
  const earlier = (state.priorSummary || []).filter(line => line.startsWith('User earlier: '))
    .map(line => line.slice('User earlier: '.length));
  return ['Earlier user messages in order', JSON.stringify(earlier),
    'Current request', state.userPrompt].join('\n');
}

async function serve(id) {
  const [entry, weights] = configs[id];
  if (!isAbsolute(entry) || !isAbsolute(weights)) throw new Error('Require absolute local paths');
  const { open } = await import(pathToFileURL(entry).href);
  const backend = await open(weights, settings);
  const path = '/' + randomUUID();
  const server = createServer(async (req, res) => {
    if (req.method !== 'POST' || req.url !== path) { res.writeHead(404).end(); return; }
    try {
      let raw = '';
      for await (const chunk of req.setEncoding('utf8')) raw += chunk;
      const start = performance.now();
      const text = await backend.complete({ system, user: raw });
      timings.push({ id, bytes: Buffer.byteLength(raw), ms: Math.round(performance.now() - start),
        inputHash: createHash('sha256').update(raw).digest('hex') });
      res.end(JSON.stringify({ text }));
    } catch { res.writeHead(500).end(); }
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const baseUrl = 'http://127.0.0.1:' + server.address().port;
  return {
    worker: () => ({ id, kind: 'api', baseUrl, async complete(_, state) {
      const result = await fetch(baseUrl + path, { method: 'POST', body: render(state),
        redirect: 'error', signal: AbortSignal.timeout(90000) });
      if (!result.ok) throw new Error('Local worker failed');
      return result.json();
    } }),
    async close() {
      await new Promise(resolve => server.close(resolve));
      await backend.close();
    },
  };
}

const hosts = [];
try {
  for (const id of order) hosts.push(await serve(id));
  const report = await runProviderContinuity({
    createWorkers: () => hosts.map(h => h.worker()), timeoutMs: 120000,
  });
  await writeFile(output, JSON.stringify({ order, frame, settings, system, timings, report }, null, 2) + '\n', { flag: 'wx' });
  console.log(order, report.worker.counts, report.direct.counts);
  if (timings.length !== report.worker.rows.length || report.worker.counts['delivery-error']) process.exitCode = 1;
} finally {
  for (const h of hosts.reverse()) await h.close();
}
