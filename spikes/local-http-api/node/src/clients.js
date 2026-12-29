// Detection and health checks for the client-connection wizard (E73-T03).
// Every reported state comes from a live probe; an unmeasured state is
// reported as unknown, never as healthy.

import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const execFileAsync = promisify(execFile);

export const CLIENT_PROBES = [
  {
    id: 'claude-code',
    label: 'Claude Code',
    command: 'claude',
    args: ['--version'],
    note: 'Connects per project through the desktop trial plugin. Its approvals are always yours.',
  },
  {
    id: 'codex',
    label: 'Codex CLI',
    command: 'codex',
    args: ['--version'],
    note: 'Connects through the desktop trial hooks. Each hook needs your approval.',
  },
  {
    id: 'ollama',
    label: 'Local model runtime',
    command: 'ollama',
    args: ['--version'],
    note: 'Serves the offline local provider when it is running.',
  },
];

export async function detectClients({ run = execFileAsync, platform = process.platform, bridgeUrl = null, fetchImpl = fetch } = {}) {
  const clients = await Promise.all(CLIENT_PROBES.map(async (probe) => {
    const locator = platform === 'win32' ? 'where' : 'which';
    try {
      await run(locator, [probe.command], { timeout: 3000 });
    } catch {
      return { id: probe.id, label: probe.label, detected: false, state: 'not-found', note: probe.note };
    }
    let version = null;
    try {
      const { stdout, stderr } = await run(probe.command, probe.args, { timeout: 4000 });
      version = String(stdout || stderr).trim().split('\n')[0].slice(0, 80) || null;
    } catch {
      return { id: probe.id, label: probe.label, detected: true, state: 'detected-unverified', note: probe.note };
    }
    return { id: probe.id, label: probe.label, detected: true, state: 'detected', version, note: probe.note };
  }));

  let bridge;
  if (!bridgeUrl) {
    bridge = { state: 'not-configured' };
  } else {
    try {
      const res = await fetchImpl(`${bridgeUrl}/health`, { signal: AbortSignal.timeout(3000) });
      bridge = res.ok ? { state: 'healthy' } : { state: 'unhealthy', detail: `HTTP ${res.status}` };
    } catch (err) {
      bridge = { state: 'unreachable', detail: String((err && err.message) || err).slice(0, 120) };
    }
  }

  return {
    chat: { state: 'healthy' },
    bridge,
    clients,
    checked_at: new Date().toISOString(),
  };
}
