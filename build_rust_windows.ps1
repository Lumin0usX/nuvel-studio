# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

$ErrorActionPreference = 'Stop'
$AppName = "N$([char]0x00DC)VEL Studio.exe"
if ($env:OS -ne 'Windows_NT') { throw 'Run this builder on Windows.' }
$Project = $PSScriptRoot
$Build = Join-Path $Project 'build/rust-studio'

function Invoke-App([string]$Program, [string[]]$Arguments, [string]$Failure) {
    # PowerShell waits for a windowed program only when its output is piped.
    & $Program $Arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw $Failure }
}

Push-Location $Project
try {
    cargo build --locked --release --features desktop --target-dir $Build
    if ($LASTEXITCODE -ne 0) { throw 'The Rust build failed.' }
    $Id = [Guid]::NewGuid().ToString('N').Substring(0, 8)
    $Output = Join-Path $Project "dist/rust-windows-$Id"
    $null = New-Item -ItemType Directory -Path $Output
    Copy-Item -LiteralPath (Join-Path $Build 'release/nuvel-studio.exe') -Destination (Join-Path $Output $AppName)
    Copy-Item -Recurse -LiteralPath (Join-Path $Project 'ui') -Destination (Join-Path $Output 'ui')
    $SourceBinary = Join-Path $Build 'release/nuvel-studio.exe'
    Invoke-App $SourceBinary @('--stage-engines', (Join-Path $Output 'bin')) 'Could not stage the standalone media engines.'
    Copy-Item -LiteralPath (Join-Path $Project 'LICENSE'), (Join-Path $Project 'THIRD_PARTY_NOTICES.md') -Destination $Output
    Invoke-App $SourceBinary @('--seal-install', $Output) 'The installation inventory could not be created.'
    $App = Join-Path $Output $AppName
    Invoke-App $App @('--verify-install') 'The Rust package failed its inventory check.'
    & (Join-Path $Project 'create_shortcut.ps1') -Target $App -Folder $Project
    Write-Output "Local app: $App"
} finally {
    Pop-Location
}
