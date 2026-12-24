# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

# Move a local build to the Recycle Bin. Without a path, use the newest one.
param([string]$App, [switch]$Yes)

$ErrorActionPreference = 'Stop'
$Name = "N$([char]0x00DC)VEL Studio"
if (-not $App) {
    $App = Get-ChildItem -Path (Join-Path $PSScriptRoot 'dist') -Directory -Filter 'rust-windows-*' -ErrorAction SilentlyContinue |
        Sort-Object CreationTime -Descending |
        ForEach-Object { Join-Path $_.FullName "$Name.exe" } |
        Where-Object { Test-Path -LiteralPath $_ } |
        Select-Object -First 1
}
if (-not $App -or -not (Test-Path -LiteralPath $App)) {
    Write-Output 'No local build was found.'
    exit 1
}
Write-Output "Uninstall: $App"
Write-Output 'Settings and downloads are kept. The app folder goes to the Recycle Bin.'
if (-not $Yes -and (Read-Host 'Continue? [y/N]') -notmatch '^\s*y') { exit 1 }
# PowerShell waits for a windowed program only when its output is piped.
& $App --uninstall | Out-Host
if ($LASTEXITCODE -ne 0) {
    Write-Output 'The app could not be uninstalled. Its folder may contain other files or be changed.'
    exit 1
}
$Folder = Split-Path -Parent $App
for ($Try = 0; (Test-Path -LiteralPath $Folder) -and $Try -lt 60; $Try++) { Start-Sleep -Milliseconds 500 }
if (Test-Path -LiteralPath $Folder) {
    Write-Output 'The app folder is still in use. Close the app and try again.'
    exit 1
}
$Shortcut = Join-Path $PSScriptRoot "$Name.lnk"
if (Test-Path -LiteralPath $Shortcut) {
    $Link = (New-Object -ComObject Shell.Application).NameSpace($PSScriptRoot).ParseName("$Name.lnk").GetLink
    if (-not (Test-Path -LiteralPath $Link.Path)) { Remove-Item -LiteralPath $Shortcut }
}
Write-Output 'Uninstalled.'
