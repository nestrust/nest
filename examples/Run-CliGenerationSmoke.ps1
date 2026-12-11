param(
    [string]$ProjectName = "generated-cli-app"
)

$ErrorActionPreference = "Stop"

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$exampleRoot = Join-Path $repoRoot "examples"
$projectRoot = Join-Path $exampleRoot $ProjectName

if (Test-Path $projectRoot) {
    Remove-Item -LiteralPath $projectRoot -Recurse -Force
}

Push-Location $exampleRoot
try {
    cargo run -p nestrs-cli -- new $ProjectName --skip-git --skip-install
    Push-Location $projectRoot
    try {
        cargo run --manifest-path (Join-Path $repoRoot "schematics/Cargo.toml") -- generate module users --path src
        cargo run --manifest-path (Join-Path $repoRoot "schematics/Cargo.toml") -- generate resource photos --path src --no-spec
        cargo check
    }
    finally {
        Pop-Location
    }
}
finally {
    Pop-Location
}

Write-Host "CLI generation smoke project is ready at $projectRoot"
