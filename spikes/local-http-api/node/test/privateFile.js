import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import fs from 'node:fs';

export function assertPrivate(file) {
  if (process.platform === 'win32') {
    // Check the actual ACL. Node reports writable NTFS files as 0666.
    execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', `
      $ErrorActionPreference = 'Stop'
      $file = $env:CHECK_PRIVATE_FILE
        $acl = [System.IO.File]::GetAccessControl($file)
        $sid = [System.Security.Principal.SecurityIdentifier]
        if ($acl.GetOwner($sid).Value -ne [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value) { exit 1 }
        $rules = $acl.GetAccessRules($true, $true, $sid)
        if (!$acl.AreAccessRulesProtected -or $rules.Count -ne 1 -or
            $rules[0].IdentityReference.Value -ne $acl.GetOwner($sid).Value -or $rules[0].AccessControlType -ne 'Allow') { exit 1 }
    `], { windowsHide: true, env: { ...process.env, CHECK_PRIVATE_FILE: file } });
  } else {
    assert.equal(fs.statSync(file).mode & 0o777, 0o600);
  }
}
