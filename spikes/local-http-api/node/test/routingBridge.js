import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';

const binary = process.env.PNEUMA_VERIFIED_BRIDGE;
export async function checker(t) {
  const dir = await mkdtemp(join(tmpdir(), 'routing-rules-'));
  const child = spawn(binary, ['--vault', join(dir, 'vault'), '--keys', join(dir, 'keys')],
    { windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
  t.after(async () => {
    if (child.exitCode === null && child.signalCode === null) {
      const closed = once(child, 'exit');
      child.kill();
      await closed;
    }
    await rm(dir, { recursive: true, force: true, maxRetries: 4 });
  });
  const [line] = await once(createInterface({ input: child.stderr }), 'line');
  assert.match(line, /^bridge listening at http:\/\/127\.0\.0\.1:\d+$/);
  return line.split(' ').at(-1);
}
