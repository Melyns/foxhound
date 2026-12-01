# Builds the launcher first, then victory.exe.
#   .\scripts\build-all.ps1
#   .\scripts\build-all.ps1 -Release
param([switch]$Release)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Push-Location $repo
try {
    & (Join-Path $repo 'scripts\build-launcher.ps1')
    if ($LASTEXITCODE -ne 0) { throw 'launcher build failed' }

    $profile = if ($Release) { 'release' } else { 'dev' }
    & cargo build -p victory --profile $profile
    if ($LASTEXITCODE -ne 0) { throw 'victory build failed' }

    $out = if ($Release) { 'target\release\victory.exe' } else { 'target\debug\victory.exe' }
    "built launcher and $out"
}
finally {
    Pop-Location
}