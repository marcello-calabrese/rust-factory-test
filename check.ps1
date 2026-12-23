# Runs every check and stops at the first failure.
Set-Location $PSScriptRoot

$checks = @(
    @('fmt', '--check'),
    @('clippy', '--all-targets', '--', '-D', 'warnings'),
    @('test')
)

foreach ($check in $checks) {
    Write-Host "== cargo $check"
    & cargo @check
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: cargo $check"
        exit 1
    }
}
Write-Host 'ALL CHECKS PASSED'
