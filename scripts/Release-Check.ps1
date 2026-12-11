param(
    [switch]$SkipTests,
    [switch]$SkipCliArtifactCheck,
    [switch]$NoAllowDirty
)

$ErrorActionPreference = "Stop"
$workspace = Split-Path -Parent $PSScriptRoot
$manifests = @(
    (Join-Path $workspace "Cargo.toml"),
    (Join-Path $workspace "nest-rust-core/Cargo.toml")
)

foreach ($manifest in $manifests) {
    & cargo +1.90.0 metadata --locked --no-deps --format-version 1 --manifest-path $manifest | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Cargo metadata failed for $manifest" }

    if (-not $SkipTests) {
        & cargo +1.90.0 test --locked --workspace --manifest-path $manifest
        if ($LASTEXITCODE -ne 0) { throw "Cargo tests failed for $manifest" }
    }
}

if (-not $SkipCliArtifactCheck) {
    $dirty = if ($NoAllowDirty) { @() } else { @("--allow-dirty") }
    & cargo +1.90.0 package --list --locked --manifest-path $manifests[1] -p nestrs-cli-rs @dirty
    if ($LASTEXITCODE -ne 0) { throw "Could not list the CLI release artifact" }
}

Write-Output "Release checks passed"
