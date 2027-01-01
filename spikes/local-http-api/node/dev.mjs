// Local installed launcher. Use only from a trusted private directory, outside
// the repository. Nothing in the current working directory selects code.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, isAbsolute } from 'node:path';

const home = import.meta.dirname;
function main([action = 'resume', ...args]) {
  const { directory, enrollment } = JSON.parse(readFileSync(join(home, 'checkout.json'), 'utf8'));
  if (![directory, enrollment].every(d => typeof d === 'string' && isAbsolute(d))) throw Error();
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) =>
    ['PATH', 'SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP', 'TMPDIR'].includes(k.toUpperCase())));
  Object.assign(env, {
    PNEUMA_PROJECT_HOME: join(home, 'state'),
    PNEUMA_PROJECT_CREDENTIAL: join(home, 'access', 'owner'),
    PNEUMA_PROJECT_CLIENT: join(home, 'access', 'assistant'),
    PNEUMA_VERIFIED_BRIDGE: join(home, process.platform === 'win32' ? 'bridge.exe' : 'bridge'),
  });
  const actions = {
    resume: ['pilot'], check: ['pilot', 'check'], trial: ['pilot', 'trial'], json: ['pilot', 'json'],
    counts: ['resume', 'counts'], history: ['pilot', 'history'],
  };
  const mcp = action === 'mcp';
  const operator = action === 'operator';
  if (Object.hasOwn(actions, action) || operator || mcp) {
    if (args.length) throw Error();
  } else if (!['init', 'record', 'correct', 'complete', 'withdraw', 'erase', 'pair',
    'approve', 'discard', 'find', 'share-find', 'share', 'share-review', 'link', 'link-check', 'status', 'changes', 'impact', 'revoke'].includes(action)) throw Error();
  const file = operator ? 'bench/operatorHandoff.mjs' : mcp ? 'project-mcp.mjs' : 'project.mjs';
  const argv = operator || mcp ? [] : Object.hasOwn(actions, action) ? actions[action] : [action, ...args];
  const child = spawnSync(process.execPath, [join(home, 'app', file), ...argv],
    { env, cwd: action === 'init' ? enrollment : directory, stdio: 'inherit', windowsHide: true });
  process.exitCode = child.status ?? 1;
}

try {
  main(process.argv.slice(2));
} catch {
  console.error('Check the trusted installation. Use resume, counts, check, trial, history, operator or a project action.');
  process.exitCode = 1;
}
