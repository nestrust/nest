param(
    [switch]$SkipTests,
    [switch]$SkipCliArtifactCheck,
    [switch]$NoAllowDirty
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$WorkspaceRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$WorkspaceRootPath = $WorkspaceRoot.Path
$AllowDirtyArgs = @()
if (-not $NoAllowDirty) {
    $AllowDirtyArgs = @("--allow-dirty")
}

function Invoke-ReleaseStep {
    param(
        [string]$Title,
        [scriptblock]$Command
    )

    Write-Host ""
    Write-Host "==> $Title"
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed with exit code $LASTEXITCODE`: $Title"
    }
}

function Assert-UnderWorkspace {
    param([string]$Path)

    $resolved = Resolve-Path $Path
    if (-not $resolved.Path.StartsWith($WorkspaceRootPath, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing to use path outside workspace: $($resolved.Path)"
    }
    return $resolved.Path
}

function Get-WorkspaceVersion {
    $versionLine = Select-String -Path (Join-Path $WorkspaceRootPath "Cargo.toml") -Pattern '^\s*version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $versionLine -or -not $versionLine.Matches[0].Groups[1].Value) {
        throw "Could not read workspace package version from Cargo.toml"
    }

    return $versionLine.Matches[0].Groups[1].Value
}

function Reset-ScratchPackage {
    param([string]$PackageName)

    $scratchRoot = Join-Path $WorkspaceRootPath "target\release-check"
    $targetRoot = Join-Path $WorkspaceRootPath "target"
    if (-not (Test-Path $targetRoot)) {
        New-Item -ItemType Directory -Path $targetRoot | Out-Null
    }

    if (-not (Test-Path $scratchRoot)) {
        New-Item -ItemType Directory -Path $scratchRoot | Out-Null
    }

    $packageScratch = Join-Path $scratchRoot $PackageName
    if (Test-Path $packageScratch) {
        $resolvedScratch = Assert-UnderWorkspace $packageScratch
        if (-not $resolvedScratch.StartsWith((Join-Path $WorkspaceRootPath "target\release-check"), [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to clean unexpected scratch path: $resolvedScratch"
        }
        Remove-Item -LiteralPath $resolvedScratch -Recurse -Force
    }

    New-Item -ItemType Directory -Path $packageScratch | Out-Null
    return $packageScratch
}

function Invoke-PackagedArtifactCheck {
    param(
        [string]$PackageName,
        [string]$PatchCrateName,
        [string]$PatchCratePath,
        [string[]]$CheckArgs = @("--all-targets")
    )

    $patchPath = (Join-Path $WorkspaceRootPath $PatchCratePath).Replace("\", "/")
    Invoke-ReleaseStep "Package artifact only: $PackageName" {
        cargo package -p $PackageName --no-verify --offline --config "patch.crates-io.$PatchCrateName.path='$PatchCratePath'" @AllowDirtyArgs
    }

    $version = Get-WorkspaceVersion
    $cratePath = Join-Path $WorkspaceRootPath "target\package\$PackageName-$version.crate"
    if (-not (Test-Path $cratePath)) {
        throw "Expected package artifact not found: $cratePath"
    }

    $packageScratch = Reset-ScratchPackage $PackageName
    tar -xf $cratePath -C $packageScratch

    $unpackedPackage = Join-Path $packageScratch "$PackageName-$version"
    $unpackedManifest = Join-Path $unpackedPackage "Cargo.toml"
    if (-not (Test-Path $unpackedManifest)) {
        throw "Unpacked manifest not found: $unpackedManifest"
    }

    Add-Content -Path $unpackedManifest -Value ""
    Add-Content -Path $unpackedManifest -Value "[workspace]"
    Add-Content -Path $unpackedManifest -Value ""
    Add-Content -Path $unpackedManifest -Value "[patch.crates-io]"
    Add-Content -Path $unpackedManifest -Value "$PatchCrateName = { path = `"$patchPath`" }"

    $artifactTargetDir = Join-Path $WorkspaceRootPath "target\release-check-target\$PackageName"
    Invoke-ReleaseStep "Check unpacked $PackageName artifact with local $PatchCrateName patch" {
        $previousTargetDir = $env:CARGO_TARGET_DIR
        $env:CARGO_TARGET_DIR = $artifactTargetDir
        try {
            cargo check --manifest-path $unpackedManifest @CheckArgs --offline
        }
        finally {
            $env:CARGO_TARGET_DIR = $previousTargetDir
        }
    }
}

Push-Location $WorkspaceRootPath
try {
    Invoke-ReleaseStep "Workspace metadata" {
        $metadataJson = cargo metadata --no-deps --format-version 1
        if ($LASTEXITCODE -ne 0) {
            exit $LASTEXITCODE
        }
        $metadata = $metadataJson | ConvertFrom-Json
        $metadata.packages | ForEach-Object {
            Write-Host ("- {0} {1}: {2}" -f $_.name, $_.version, $_.manifest_path)
        }
    }

    if (-not $SkipTests) {
        Invoke-ReleaseStep "Workspace tests" {
            cargo test --workspace --quiet
        }
    }

    $registryIndependentPackages = @("nest", "nestrs-config", "schematics")
    foreach ($package in $registryIndependentPackages) {
        Invoke-ReleaseStep "Package verify: $package" {
            cargo package -p $package --offline @AllowDirtyArgs
        }
    }

    if (-not $SkipCliArtifactCheck) {
        Invoke-PackagedArtifactCheck -PackageName "nestrs-config" -PatchCrateName "nest" -PatchCratePath "nest" -CheckArgs @("--all-targets", "--all-features")
        Invoke-PackagedArtifactCheck -PackageName "cqrs" -PatchCrateName "nest" -PatchCratePath "nest"
        Invoke-PackagedArtifactCheck -PackageName "cli" -PatchCrateName "schematics" -PatchCratePath "schematics"
    }

    Write-Host ""
    Write-Host "Release check complete."
    Write-Host "Dependent crates were checked with local patch entries only."
    Write-Host "Registry-backed verification still requires the workspace nest crate before nestrs-config --all-features and cqrs, and schematics before cli."
}
finally {
    Pop-Location
}
