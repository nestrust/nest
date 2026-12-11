param(
    [switch]$SkipTests,
    [switch]$SkipCliArtifactCheck,
    [switch]$NoAllowDirty
)

$ErrorActionPreference = "Stop"
$workspace = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $workspace "Cargo.toml"

& cargo +1.90.0 metadata --locked --no-deps --format-version 1 --manifest-path $manifest | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Cargo metadata failed for $manifest" }

if (-not $SkipTests) {
    & cargo +1.90.0 test --locked --workspace --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw "Cargo tests failed for $manifest" }
}

if (-not $SkipCliArtifactCheck) {
    $dirty = if ($NoAllowDirty) { @() } else { @("--allow-dirty") }
    & cargo +1.90.0 package --list --locked --manifest-path $manifest -p nestrs-cli-rs @dirty
    if ($LASTEXITCODE -ne 0) { throw "Could not list the CLI release artifact" }
}

Write-Output "Release checks passed"
