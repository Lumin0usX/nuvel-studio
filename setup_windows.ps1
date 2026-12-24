# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

# Install what is missing, then build the app and its shortcut.
#   -Check  only report what is missing
#   -Yes    install without asking
param([switch]$Check, [switch]$Yes)

$ErrorActionPreference = 'Stop'

function Update-SessionPath {
    # Installers change the stored PATH, not the one this console started with.
    $env:Path = @(
        [Environment]::GetEnvironmentVariable('Path', 'Machine'),
        [Environment]::GetEnvironmentVariable('Path', 'User'),
        (Join-Path $env:USERPROFILE '.cargo\bin'),
        $env:Path
    ) -join ';'
}

function Test-BuildTools {
    $Finder = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $Finder)) { return $false }
    [bool](& $Finder -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
}

function Test-WebView {
    $Client = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    foreach ($Key in "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$Client", "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$Client") {
        $Version = (Get-ItemProperty -LiteralPath $Key -ErrorAction SilentlyContinue).pv
        if ($Version -and $Version -ne '0.0.0.0') { return $true }
    }
    $false
}

function Test-Program([string]$Name) { [bool](Get-Command "$Name.exe" -ErrorAction SilentlyContinue) }

function Get-Missing {
    if (-not (Test-Program 'cargo')) { @{ Name = 'Rust'; Id = 'Rustlang.Rustup' } }
    if (-not (Test-BuildTools)) {
        @{ Name = 'Visual Studio C++ Build Tools (several GB)'; Id = 'Microsoft.VisualStudio.2022.BuildTools'
           Override = '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended' }
    }
    if (-not (Test-WebView)) { @{ Name = 'Microsoft Edge WebView2 Runtime'; Id = 'Microsoft.EdgeWebView2Runtime' } }
    if (-not (Test-Program 'yt-dlp')) { @{ Name = 'yt-dlp (video and audio)'; Id = 'yt-dlp.yt-dlp' } }
    if (-not (Test-Program 'gallery-dl')) { @{ Name = 'gallery-dl (image posts)'; Id = 'mikf.gallery-dl' } }
    if (-not (Test-Program 'ffmpeg')) { @{ Name = 'FFmpeg (merging and converting)'; Id = 'Gyan.FFmpeg' } }
}

Update-SessionPath
$Missing = @(Get-Missing)
if ($Missing) {
    Write-Output 'Missing:'
    $Missing | ForEach-Object { Write-Output "  - $($_.Name)  [$($_.Id)]" }
} else {
    Write-Output 'Everything needed is already installed.'
}
if ($Check) { exit [int][bool]$Missing }

if ($Missing) {
    if (-not (Test-Program 'winget')) {
        Write-Output 'Install the programs above, or App Installer from the Microsoft Store, then run install.bat again.'
        exit 1
    }
    Write-Output "They will be installed with winget under each publisher's own license."
    if (-not $Yes -and (Read-Host 'Install them now? [Y/n]') -match '^\s*n') { exit 1 }
    foreach ($Package in $Missing) {
        Write-Output "Installing $($Package.Name)..."
        $Arguments = @('install', '--exact', '--id', $Package.Id, '--source', 'winget', '--accept-package-agreements', '--accept-source-agreements')
        if ($Package.Override) { $Arguments += '--override', $Package.Override }
        & winget $Arguments
    }
    # winget reports "already installed" and "restart needed" as failures, so
    # look for the programs instead of trusting its exit code.
    Update-SessionPath
    $Missing = @(Get-Missing)
    if ($Missing) {
        Write-Output 'Still missing:'
        $Missing | ForEach-Object { Write-Output "  - $($_.Name)" }
        Write-Output 'Restart Windows if an installer asked for it, then run install.bat again.'
        exit 1
    }
}

try {
    & (Join-Path $PSScriptRoot 'build_rust_windows.ps1')
} catch {
    Write-Output "Installation failed: $_"
    exit 1
}
Write-Output ''
Write-Output "Finished. Open the N$([char]0x00DC)VEL Studio shortcut in this folder."
