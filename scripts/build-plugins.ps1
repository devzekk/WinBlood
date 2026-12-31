# Builds every plugin and copies the exes listed in payload.txt into payload\. No admin needed.
#   powershell -ExecutionPolicy Bypass -File scripts\build-plugins.ps1
# cargo only rebuilds what changed, so this is also the fast path after editing one plugin.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
# Packaging and local updates expect native target/release paths, not redirected targets.
if ($env:CARGO_TARGET_DIR -or $env:CARGO_BUILD_TARGET_DIR -or $env:CARGO_BUILD_TARGET) {
    throw 'Unset Cargo target directory/target overrides before packaging'
}
# The compiler writes source paths into the programs, and with them the account name of whoever builds. Shared exes must not
# carry it. crt-static: the programs run without the Visual C++ runtime installed.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $HOME '.rustup' }
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', '-C', 'link-arg=/PDBALTPATH:%_PDB%',
    "--remap-path-prefix=$HOME=home", "--remap-path-prefix=$rustup=rustup", "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$root=winblood") -join [char]0x1f
# Stops when `$file` still holds the profile folder of this account.
function Assert-Anonymous([string]$file) {
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($file)).Replace([string][char]0, '')
    foreach ($p in $HOME, $HOME.Replace('\', '/')) {
        if ($text.IndexOf($p, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "The account's folder is written inside $file" }
    }
}
function Build([string]$dir, [string[]]$a) {
    Push-Location $dir
    try {
        cargo build --release --locked --message-format=json-render-diagnostics @a | ForEach-Object {
            $message = $_ | ConvertFrom-Json
            if ($message.reason -eq 'compiler-artifact' -and $message.executable) {
                [IO.Path]::GetFullPath($message.executable)
            }
        }
        if ($LASTEXITCODE) { throw "cargo build failed in $dir" }
    } finally { Pop-Location }
}
$built = @(Build $root '--workspace', '--exclude', 'plugin-launcher' # plugins before the launcher
    Build "$root\plugins\rust-search" @()) # separate workspace (panic = unwind)
# Validate every expected executable against this build before changing the payload.
$payload = foreach ($l in Get-Content "$root\scripts\payload.txt") {
    if ($l -match '^\s*(#|$)') { continue }
    $name, $src = $l -split '=', 2
    $source = [IO.Path]::GetFullPath((Join-Path $root $src.Trim()))
    if ($built -notcontains $source -or -not (Test-Path -LiteralPath $source -PathType Leaf)) {
        throw "Expected build output not found: $source"
    }
    Assert-Anonymous $source
    @{ name = $name.Trim(); source = $source }
}
New-Item -ItemType Directory -Force "$root\payload" | Out-Null
foreach ($file in $payload) {
    Copy-Item -LiteralPath $file.source -Destination (Join-Path "$root\payload" $file.name) -Force
}
Write-Host "payload\ refreshed"
