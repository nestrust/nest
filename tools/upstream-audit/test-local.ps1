# Run from the extracted CP24 workspace. No manual installation of crates needed.
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location -LiteralPath $root
$log = Join-Path $root 'cp24-local-test.log'
"CP24 native Rust test layout, Core + Macros validation $(Get-Date -Format o)" | Set-Content -LiteralPath $log -Encoding utf8
function Invoke-TestStep {
    param([string]$Program, [string[]]$Arguments)
    "`n> $Program $($Arguments -join ' ')" | Tee-Object -FilePath $log -Append | Out-Host
    if (-not (Get-Command $Program -ErrorAction SilentlyContinue)) {
        "NOT FOUND: $Program" | Tee-Object -FilePath $log -Append | Out-Host
        return 127
    }
    & $Program @Arguments 2>&1 | Tee-Object -FilePath $log -Append | Out-Host
    $code = $LASTEXITCODE
    "EXIT: $code" | Tee-Object -FilePath $log -Append | Out-Host
    return $code
}
$failed = 0
$steps = @(
    @{ p='rustc'; a=@('--version') },
    @{ p='cargo'; a=@('--version') },
    @{ p='cargo'; a=@('fetch') },
    @{ p='cargo'; a=@('fmt','--all','--','--check') },
    @{ p='cargo'; a=@('check','--locked','--workspace','--all-targets') },
    @{ p='cargo'; a=@('clippy','--locked','--workspace','--all-targets','--','-D','warnings') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::modules_container') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::compiler') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::container::') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::module::') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::instance_wrapper::') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::settlement_signal::') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::instance_links_host::') },
    @{ p='cargo'; a=@('test','--locked','-p','nestrs-nest','--lib','unit_tests::injector::resolution::') },
    @{ p='cargo'; a=@('test','--locked','--workspace','--','--list') },
    @{ p='cargo'; a=@('test','--locked','--workspace','--','--test-threads=8') },
    @{ p='cargo'; a=@('build','--locked','--workspace','--release') },
    @{ p='cargo'; a=@('test','--locked','--workspace','--release','--','--test-threads=8') }
)
foreach ($step in $steps) {
    $code = Invoke-TestStep -Program $step.p -Arguments $step.a
    if ($code -ne 0) { $failed = 1 }
    if ($code -ne 0 -and ($step.p -eq 'rustc' -or $step.a[0] -eq 'fetch')) { break }
}
if ($failed -eq 0) {
    if (Get-Command python -ErrorAction SilentlyContinue) {
        if ((Invoke-TestStep -Program 'python' -Arguments @('tools/upstream-audit/check-macros.py')) -ne 0) { $failed = 1 }
    } else { 'SKIPPED compile-fail fixtures: Python not found' | Tee-Object -FilePath $log -Append | Out-Host }
}
"Validation exit=$failed; send cp24-local-test.log and generated Cargo.lock." | Tee-Object -FilePath $log -Append | Out-Host
exit $failed
