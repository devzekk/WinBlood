# Full build: every plugin into payload\, then the launcher with all of them embedded (one self-contained exe).
#   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
# Close a running WinBlood.exe first.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. "$PSScriptRoot\build-plugins.ps1"
$exe = Join-Path $root 'target\release\WinBlood.exe'
if ((Build $root '-p', 'plugin-launcher') -notcontains $exe -or -not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw "Expected launcher build output not found: $exe"
}
Assert-Anonymous $exe
Write-Host "done: $exe"
