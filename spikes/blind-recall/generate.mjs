// Standard input adapter for a caller-supplied, local generation backend.
// The backend exports open(path, settings) and returns { complete, close }.
// A request contains only the two instruction and question strings.
import { pathToFileURL } from 'node:url';
import { createInterface } from 'node:readline';
import { resolve } from 'node:path';

const [entry, weights, size = '1536', limit = '24'] = process.argv.slice(2);
const { open } = await import(pathToFileURL(resolve(entry)).href);
const backend = await open(resolve(weights), {
  contextSize: Number(size), threads: 4, temperature: 0, seed: 42, maxTokens: Number(limit)
});
try {
  process.stdout.write('ready\n');
  for await (const line of createInterface({ input: process.stdin })) {
    const { system, user } = JSON.parse(line);
    const answer = await backend.complete({ system, user });
    if (typeof answer !== 'string') throw new Error('missing generation');
    process.stdout.write(JSON.stringify({ answer }) + '\n');
  }
} finally {
  await backend.close();
}
