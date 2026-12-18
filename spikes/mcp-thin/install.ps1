# Local Windows trial. Keep all runtime data outside the repository.
[CmdletBinding()]
param([switch]$SkipBuild, [switch]$InstallPlugin)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$trial = Join-Path $env:LOCALAPPDATA 'Pneuma/DesktopTrial'
Push-Location -LiteralPath $repo
try {
    Get-Command node -ErrorAction Stop | Out-Null
    if (-not $SkipBuild) {
        cargo build --locked --release --manifest-path spikes/mcp-thin/Cargo.toml
        if ($LASTEXITCODE) { throw 'Release build failed' }
    }
    $exe = 'spikes/mcp-thin/target/release/pneuma-mcp-thin.exe'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build the MCP binary first' }
    foreach ($dir in @((Split-Path $trial), $trial)) {
        if (-not (Test-Path -LiteralPath $dir)) {
            New-Item -ItemType Directory -Path $dir | Out-Null
        }
        if ((Get-Item -LiteralPath $dir -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw 'Trial folder cannot be a link'
        }
    }
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl = Get-Acl -LiteralPath $trial
    $owner = $acl.GetOwner([Security.Principal.SecurityIdentifier])
    if (-not $owner.Equals($sid)) {
        if (-not $owner.IsWellKnown([Security.Principal.WellKnownSidType]::BuiltinAdministratorsSid) -or
            (Get-ChildItem -Force -LiteralPath $trial)) { throw 'Trial folder has another owner' }
        $acl.SetOwner($sid)
    }
    $acl.SetAccessRuleProtection($true, $false)
    $acl.SetAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
        $sid, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow'))
    if ($acl.Access | Where-Object { $_.IdentityReference.Translate([Security.Principal.SecurityIdentifier]) -ne $sid }) {
        throw 'Trial folder has additional explicit access rules'
    }
    Set-Acl -LiteralPath $trial -AclObject $acl
    # A running desktop process can keep an older executable open.
    # Publish the hash only after copying and checking the entire release.
    $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
    $target = Join-Path $trial "pneuma-$hash.exe"
    if (-not (Test-Path -LiteralPath $target)) {
        Copy-Item -LiteralPath $exe -Destination $target
    }
    if ((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -ne $hash) {
        throw 'Installed binary does not match the release'
    }
    Copy-Item -LiteralPath 'NOTICE','LICENSE' -Destination $trial
    $pointer = Join-Path $trial 'active.sha256'
    $tmp = Join-Path $trial ([Guid]::NewGuid().ToString() + '.tmp')
    [IO.File]::WriteAllText($tmp, $hash, [Text.Encoding]::ASCII)
    if (Test-Path -LiteralPath $pointer) {
        [IO.File]::Replace($tmp, $pointer, [NullString]::Value)
    } else {
        [IO.File]::Move($tmp, $pointer)
    }
    if ($InstallPlugin) {
        codex plugin marketplace add $repo
        if ($LASTEXITCODE) { throw 'Marketplace registration failed' }
        codex plugin add pneuma@pneuma-local
        if ($LASTEXITCODE) { throw 'Plugin installation failed' }
    }
    Write-Output "Synthetic trial installed in $trial"
} finally {
    Pop-Location
}
