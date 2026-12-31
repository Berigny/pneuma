import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

// Node's creation mode cannot set a Windows ACL. Restrict a new, empty
// file to its owner before writing any key or mapping. Leave an existing
// file's permissions alone.
export function writePrivate(file, text, fresh = !fs.existsSync(file)) {
  if (process.platform === 'win32' && fresh) {
    const fd = fs.openSync(file, 'wx');
    try {
      const shell = path.join(process.env.SystemRoot, 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');
      execFileSync(shell, ['-NoProfile', '-NonInteractive', '-Command', `
        $ErrorActionPreference = 'Stop'
        $user = [System.Security.Principal.WindowsIdentity]::GetCurrent().User
        $acl = [System.Security.AccessControl.FileSecurity]::new()
        $acl.SetOwner($user)
        $acl.SetAccessRuleProtection($true, $false)
        $acl.AddAccessRule([System.Security.AccessControl.FileSystemAccessRule]::new($user, 'FullControl', 'Allow'))
        [System.IO.File]::SetAccessControl($env:PII_NEW_FILE, $acl)
      `], { windowsHide: true, stdio: 'pipe', env: {
        SystemRoot: process.env.SystemRoot, PII_NEW_FILE: file,
      } });
      fs.writeFileSync(fd, text);
    } finally {
      fs.closeSync(fd);
    }
    return;
  }
  fs.writeFileSync(file, text, { mode: 0o600, flag: fresh ? 'wx' : 'w' });
}
