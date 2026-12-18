// The trial runs in a private folder created by the Windows installer.
// Inherit the pipes directly so the launcher cannot rewrite protocol bytes.
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const root = path.join(process.env.LOCALAPPDATA, 'Pneuma', 'DesktopTrial');
const hash = require('node:fs').readFileSync(path.join(root, 'active.sha256'), 'ascii');
if (!/^[A-F0-9]{64}$/.test(hash)) throw new Error('Invalid Pneuma trial release');
const binary = path.join(root, 'pneuma-' + hash + '.exe');
const result = spawnSync(binary, ['--client', 'codex-cli', '--vault', path.join(root, 'trial-v1')], {
  stdio: 'inherit', windowsHide: true
});
if (result.error) console.error('Install the local Pneuma trial before starting the plugin.');
process.exitCode = result.status ?? 1;
