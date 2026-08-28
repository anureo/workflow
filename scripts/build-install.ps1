<##
.SYNOPSIS
    Build Anureo Workflow in release mode and install the binary for the current user.

.DESCRIPTION
    Runs `cargo build --release`, copies the resulting binary to
    %USERPROFILE%\.anureo\bin, then runs `anureo-workflow install` using that exact binary.

.EXAMPLE
    .\scripts\build-install.ps1
##>

[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\")).Path
$releaseBinary = Join-Path $repoRoot "target\release\anureo-workflow.exe"
$installDir = Join-Path $env:USERPROFILE ".anureo\bin"
$installedBinary = Join-Path $installDir "anureo-workflow.exe"

Push-Location $repoRoot
try {
    $runningAnureoWorkflow = @(Get-Process -Name "anureo-workflow" -ErrorAction SilentlyContinue)
    if ($runningAnureoWorkflow.Count -gt 0) {
        Write-Host "==> Stopping running Anureo Workflow process(es)"
        $runningAnureoWorkflow | Stop-Process -Force -ErrorAction Stop
    }

    Write-Host "==> Building Anureo Workflow (release)"
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed with exit code $LASTEXITCODE"
    }

    if (-not (Test-Path -LiteralPath $releaseBinary -PathType Leaf)) {
        throw "Release binary not found: $releaseBinary"
    }

    Write-Host "==> Installing binary to $installDir"
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    Copy-Item -LiteralPath $releaseBinary -Destination $installedBinary -Force

    # Make the current PowerShell process resolve `anureo-workflow` from the freshly
    # installed location, while also invoking the exact copied binary below.
    if (($env:PATH -split ';') -notcontains $installDir) {
        $env:PATH = "$installDir;$env:PATH"
    }

    Write-Host "==> Verifying installed binary"
    & $installedBinary --version
    if ($LASTEXITCODE -ne 0) {
        throw "Installed Anureo Workflow binary failed version check"
    }

    Write-Host "==> Running anureo-workflow install"
    & $installedBinary install
    if ($LASTEXITCODE -ne 0) {
        throw "anureo-workflow install failed with exit code $LASTEXITCODE"
    }

    Write-Host ""
    Write-Host "==> Anureo Workflow installed successfully: $installedBinary" -ForegroundColor Green
}
finally {
    Pop-Location
}
