// Run on a separate trusted verifier. Supply a dedicated Ed25519 signing
// key on a private pipe. Neither repo inputs nor the chat host select a key.
import { createPrivateKey, sign } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { checkMessage } from '../../spikes/local-http-api/node/src/projectChecks.js';

try {
  const args = process.argv.slice(2);
  if (args.length !== 5 || process.stdin.isTTY) throw Error();
  const result = spawnSync('python3', ['-I', '-B', join(import.meta.dirname, 'project_check.py'), ...args],
    { cwd: import.meta.dirname, encoding: 'utf8', timeout: 120000, maxBuffer: 65536, windowsHide: true });
  if (result.status !== 0) throw Error();
  const payload = JSON.parse(result.stdout);
  const chunks = [];
  let size = 0;
  for await (const chunk of process.stdin) {
    size += chunk.length;
    if (size > 1024) throw Error();
    chunks.push(chunk);
  }
  const key = createPrivateKey({ key: Buffer.concat(chunks), format: 'der', type: 'pkcs8' });
  if (key.asymmetricKeyType !== 'ed25519' || payload.expires <= Date.now()) throw Error();
  const signature = sign(null, checkMessage(payload), key).toString('base64url');
  process.stdout.write(JSON.stringify({ payload, signature }) + '\n');
} catch {
  process.stderr.write('No attestation. Check the verifier, revision, job and named test.\n');
  process.exitCode = 1;
}
