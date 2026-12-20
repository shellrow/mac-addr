#!/usr/bin/env pwsh
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Invoke-CargoPair {
    param([string[]]$CargoArgs = @())

    Write-Host "=== cargo build and test $($CargoArgs -join ' ') ==="
    cargo build @CargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    cargo test @CargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Invoke-CargoPair -CargoArgs @('--no-default-features')
foreach ($features in 'alloc', 'serde', 'alloc,serde') {
    Invoke-CargoPair -CargoArgs @('--no-default-features', '--features', $features)
}

Invoke-CargoPair
Invoke-CargoPair -CargoArgs @('--features', 'alloc')
Invoke-CargoPair -CargoArgs @('--features', 'serde')
Invoke-CargoPair -CargoArgs @('--all-features')
