param(
  [string]$UpstreamRoot = ".\nestjs-upstream\packages",
  [string]$RustRoot = ".\nest\src",
  [string]$OutputPath = ".\docs\UPSTREAM_TO_RUST_MAP.md",
  [string]$GapsPath = ".\docs\UPSTREAM_TO_RUST_GAPS.md",
  [switch]$IncludeTests,
  [switch]$CreateMissingFiles
)

$ErrorActionPreference = "Stop"

function Convert-PathSegmentToRust {
  param([string]$Segment)

  $value = $Segment
  $value = $value -replace "platform-express", "platform_axum"
  $value = $value -replace "platform-fastify", "platform_actix"
  $value = $value -replace "platform-socket\.io", "platform_socket_io"
  $value = $value -replace "platform-ws", "platform_ws"
  $value = $value -replace "socket\.io", "socket_io"
  $value = $value -replace "express", "axum"
  $value = $value -replace "fastify", "actix"
  $value = $value -replace "-", "_"
  $value = $value -replace "\.", "_"
  $value
}

function Convert-SymbolToRust {
  param([string]$Name)

  if ($Name -cmatch "^[A-Z0-9_]+$") {
    return $Name
  }

  $value = $Name -creplace "([a-z0-9])([A-Z])", '$1_$2'
  $value = $value -replace "-", "_"
  $value.ToLowerInvariant()
}

function Get-ExpectedRustPath {
  param(
    [string]$RelativeTsPath,
    [string]$RustRootPath
  )

  $withoutExt = $RelativeTsPath -replace "\.ts$", ""
  $parts = @($withoutExt -split "\\")
  $package = Convert-PathSegmentToRust $parts[0]
  $rest = @()
  if ($parts.Count -gt 1) {
    $rest = @($parts[1..($parts.Count - 1)] | ForEach-Object { Convert-PathSegmentToRust $_ })
  }

  if ($rest.Count -eq 0) {
    return Join-Path $RustRootPath "$package.rs"
  }

  if ($rest[-1] -eq "index") {
    $dirs = @($package)
    if ($rest.Count -gt 1) {
      $dirs += @($rest[0..($rest.Count - 2)])
    }
    $modPath = Join-Path $RustRootPath (($dirs -join "\") + "\mod.rs")
    $siblingPath = Join-Path $RustRootPath (($dirs -join "\") + ".rs")
    if (Test-Path -LiteralPath $siblingPath) {
      return $siblingPath
    }
    return $modPath
  }

  Join-Path $RustRootPath (($package + "\" + ($rest -join "\")) + ".rs")
}

function Get-UpstreamSymbols {
  param([string]$Path)

  $text = Get-Content -Raw -LiteralPath $Path
  $symbols = New-Object System.Collections.Generic.List[string]

  $patterns = @(
    "(?m)^\s*export\s+(?:abstract\s+)?class\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+interface\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+enum\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+type\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+(?:async\s+)?function\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+const\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+let\s+([A-Za-z_][A-Za-z0-9_]*)",
    "(?m)^\s*export\s+var\s+([A-Za-z_][A-Za-z0-9_]*)"
  )

  foreach ($pattern in $patterns) {
    foreach ($match in [regex]::Matches($text, $pattern)) {
      if (-not $symbols.Contains($match.Groups[1].Value)) {
        $symbols.Add($match.Groups[1].Value)
      }
    }
  }

  foreach ($match in [regex]::Matches($text, "(?m)^\s*(?:public\s+|private\s+|protected\s+)?(?:async\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*\(")) {
    $name = $match.Groups[1].Value
    if ($name -notin @("if", "for", "while", "switch", "catch", "function", "constructor", "return", "super") -and -not $symbols.Contains($name)) {
      $symbols.Add($name)
    }
  }

  $symbols | Sort-Object
}

function Get-RustSymbols {
  param([string]$Path)

  if (-not (Test-Path -LiteralPath $Path)) {
    return @()
  }

  $text = Get-Content -Raw -LiteralPath $Path
  $symbols = New-Object System.Collections.Generic.List[string]
  foreach ($match in [regex]::Matches($text, "(?m)^\s*pub(?:\([^)]+\))?\s+(?:async\s+)?(?:struct|enum|trait|fn|type|const|static)\s+([A-Za-z_][A-Za-z0-9_]*)")) {
    if (-not $symbols.Contains($match.Groups[1].Value)) {
      $symbols.Add($match.Groups[1].Value)
    }
  }
  $symbols | Sort-Object
}

function Get-AggregateCandidate {
  param([string]$ExpectedPath)

  $directory = Split-Path -Parent $ExpectedPath
  while ($directory -and $directory.StartsWith((Resolve-Path $RustRoot).Path)) {
    $candidate = Join-Path $directory "mod.rs"
    if (Test-Path -LiteralPath $candidate) {
      return $candidate
    }
    $parent = Split-Path -Parent $directory
    if ($parent -eq $directory) {
      break
    }
    $directory = $parent
  }
  $null
}

$upstreamResolved = (Resolve-Path $UpstreamRoot).Path
$rustResolved = (Resolve-Path $RustRoot).Path
$outputResolved = Join-Path (Resolve-Path ".").Path $OutputPath
$gapsResolved = Join-Path (Resolve-Path ".").Path $GapsPath

$sourceFiles = Get-ChildItem -Recurse -File -Include *.ts -Path $upstreamResolved |
  Where-Object {
    $_.FullName -notmatch "\\node_modules\\|\\dist\\|\\coverage\\" -and
    ($IncludeTests -or $_.FullName -notmatch "\\test\\") -and
    $_.Name -notin @("tsconfig.ts")
  } |
  Sort-Object FullName

$rows = New-Object System.Collections.Generic.List[object]

foreach ($file in $sourceFiles) {
  $relative = $file.FullName.Substring($upstreamResolved.Length + 1)
  $expected = Get-ExpectedRustPath -RelativeTsPath $relative -RustRootPath $rustResolved
  $exists = Test-Path -LiteralPath $expected
  $aggregate = $null
  if (-not $exists) {
    $aggregate = Get-AggregateCandidate $expected
  }

  $upstreamSymbols = @(Get-UpstreamSymbols $file.FullName)

  if ($CreateMissingFiles -and -not $exists) {
    $targetDirectory = Split-Path -Parent $expected
    New-Item -ItemType Directory -Force -Path $targetDirectory | Out-Null
    $sourcePath = "nestjs-upstream/packages/" + $relative.Replace("\", "/")
    $placeholder = @(
      "//! Source: $sourcePath."
      "//!"
      "//! Reserved for the 1-1 Rust port of the upstream TypeScript file."
      ""
    )
    Set-Content -LiteralPath $expected -Value $placeholder -Encoding UTF8
    $exists = $true
  } elseif ($CreateMissingFiles -and $exists) {
    $firstLine = Get-Content -LiteralPath $expected -TotalCount 1
    if ($firstLine -eq '//! Source: $sourcePath.') {
      $sourcePath = "nestjs-upstream/packages/" + $relative.Replace("\", "/")
      $placeholder = @(
        "//! Source: $sourcePath."
        "//!"
        "//! Reserved for the 1-1 Rust port of the upstream TypeScript file."
        ""
      )
      Set-Content -LiteralPath $expected -Value $placeholder -Encoding UTF8
    }
  }

  $rustSymbolSource = if ($exists) { $expected } elseif ($aggregate) { $aggregate } else { $null }
  $rustSymbols = if ($rustSymbolSource) { @(Get-RustSymbols $rustSymbolSource) } else { @() }

  $mappedSymbols = New-Object System.Collections.Generic.List[string]
  $missingSymbols = New-Object System.Collections.Generic.List[string]
  foreach ($symbol in $upstreamSymbols) {
    $rustName = Convert-SymbolToRust $symbol
    if ($rustSymbols -contains $symbol -or $rustSymbols -contains $rustName) {
      $mappedSymbols.Add("$symbol->$rustName")
    } else {
      $missingSymbols.Add("$symbol->$rustName")
    }
  }

  $status = if ($exists -and $missingSymbols.Count -eq 0) {
    "mapped"
  } elseif ($exists) {
    "file-mapped-symbol-gaps"
  } elseif ($aggregate) {
    "aggregate-file-needs-split"
  } else {
    "missing-file"
  }

  $rows.Add([pscustomobject]@{
    Upstream = $relative.Replace("\", "/")
    ExpectedRust = $expected.Substring($rustResolved.Length + 1).Replace("\", "/")
    AggregateRust = if ($aggregate) { $aggregate.Substring($rustResolved.Length + 1).Replace("\", "/") } else { "" }
    Status = $status
    UpstreamSymbols = $upstreamSymbols
    MappedSymbols = $mappedSymbols
    MissingSymbols = $missingSymbols
  })
}

$generatedAt = Get-Date -Format "yyyy-MM-dd HH:mm:ss zzz"
$summary = $rows | Group-Object Status | Sort-Object Name

$lines = New-Object System.Collections.Generic.List[string]
$bt = '`'
$scriptName = "${bt}scripts/Update-NestParityMap.ps1${bt}"
$lines.Add("# Upstream To Rust 1-1 Map")
$lines.Add("")
$lines.Add("Generated by $scriptName at $generatedAt.")
$lines.Add("")
$scopeText = if ($IncludeTests) { "runtime and test TypeScript source file" } else { "runtime TypeScript source file" }
$lines.Add("Scope: every $scopeText under ${bt}nestjs-upstream/packages/**$bt, mapped to the canonical Rust path under ${bt}nest/src/**$bt. Index files map to ${bt}mod.rs$bt; TypeScript suffixes such as ${bt}.decorator$bt, ${bt}.interface$bt, ${bt}.exception$bt, ${bt}.util$bt, and ${bt}.enum$bt map to snake_case Rust file names. Platform mappings: ${bt}platform-express$bt -> ${bt}platform_axum$bt, ${bt}platform-fastify$bt -> ${bt}platform_actix$bt, ${bt}platform-socket.io$bt -> ${bt}platform_socket_io$bt, ${bt}platform-ws$bt -> ${bt}platform_ws$bt.")
$lines.Add("")
$lines.Add("## Summary")
$lines.Add("")
$lines.Add("| Status | Count |")
$lines.Add("| --- | ---: |")
foreach ($item in $summary) {
  $statusName = "$bt$($item.Name)$bt"
  $lines.Add("| $statusName | $($item.Count) |")
}
$lines.Add("| ${bt}total${bt} | $($rows.Count) |")
$lines.Add("")
$lines.Add("## File And Symbol Map")
$lines.Add("")
$lines.Add("| Upstream file | Expected Rust file | Aggregate fallback | Status | Upstream symbols | Missing Rust symbols |")
$lines.Add("| --- | --- | --- | --- | --- | --- |")
foreach ($row in $rows) {
  $upstreamSymbols = if ($row.UpstreamSymbols.Count) { ($row.UpstreamSymbols -join ", ") } else { "" }
  $missingSymbols = if ($row.MissingSymbols.Count) { ($row.MissingSymbols -join ", ") } else { "" }
  $upstreamFile = "$bt$($row.Upstream)$bt"
  $expectedFile = "$bt$($row.ExpectedRust)$bt"
  $aggregate = if ($row.AggregateRust) { "$bt$($row.AggregateRust)$bt" } else { "" }
  $statusName = "$bt$($row.Status)$bt"
  $lines.Add("| $upstreamFile | $expectedFile | $aggregate | $statusName | $upstreamSymbols | $missingSymbols |")
}

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $outputResolved) | Out-Null
Set-Content -LiteralPath $outputResolved -Value $lines -Encoding UTF8

$gapRows = @($rows | Where-Object { $_.Status -ne "mapped" })
$gapLines = New-Object System.Collections.Generic.List[string]
$gapLines.Add("# Upstream To Rust Gaps")
$gapLines.Add("")
$gapLines.Add("Generated by $scriptName at $generatedAt.")
$gapLines.Add("")
$gapLines.Add("This file is intentionally short and actionable. The full canonical map lives in ${bt}docs/UPSTREAM_TO_RUST_MAP.md$bt.")
$gapLines.Add("")
$gapLines.Add("| Status | Count |")
$gapLines.Add("| --- | ---: |")
foreach ($item in ($gapRows | Group-Object Status | Sort-Object Name)) {
  $statusName = "$bt$($item.Name)$bt"
  $gapLines.Add("| $statusName | $($item.Count) |")
}
$gapLines.Add("")
$gapLines.Add("## Files To Split Or Create")
$gapLines.Add("")
$gapLines.Add("| Upstream file | Expected Rust file | Current aggregate | Missing symbols |")
$gapLines.Add("| --- | --- | --- | --- |")
foreach ($row in $gapRows) {
  $upstreamFile = "$bt$($row.Upstream)$bt"
  $expectedFile = "$bt$($row.ExpectedRust)$bt"
  $aggregate = if ($row.AggregateRust) { "$bt$($row.AggregateRust)$bt" } else { "" }
  $missingSymbols = if ($row.MissingSymbols.Count) { ($row.MissingSymbols -join ", ") } else { "" }
  $gapLines.Add("| $upstreamFile | $expectedFile | $aggregate | $missingSymbols |")
}

Set-Content -LiteralPath $gapsResolved -Value $gapLines -Encoding UTF8

Write-Host "Wrote $OutputPath"
Write-Host "Wrote $GapsPath"
foreach ($item in $summary) {
  Write-Host "$($item.Name): $($item.Count)"
}
Write-Host "total: $($rows.Count)"
