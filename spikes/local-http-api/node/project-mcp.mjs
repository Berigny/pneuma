#!/usr/bin/env node
import { createProjectMcp, serveProjectMcp } from './src/projectMcp.js';

process.stdout.on('error', () => {
  process.exitCode = 1;
  process.stdin.destroy();
});

try {
  if (process.argv.length !== 2) throw new Error();
  const handle = createProjectMcp({
    directory: process.cwd(), clientPath: process.env.PNEUMA_PROJECT_CLIENT,
    bridge: process.env.PNEUMA_VERIFIED_BRIDGE,
    stateDir: process.env.PNEUMA_PROJECT_HOME,
    credentialPath: process.env.PNEUMA_PROJECT_CREDENTIAL,
  }, { maxBytes: Number(process.env.PNEUMA_PROJECT_BYTES ?? 8192) });
  await serveProjectMcp(process.stdin, process.stdout, handle);
} catch {
  process.stderr.write('Project MCP unavailable.\n');
  process.exitCode = 1;
}
