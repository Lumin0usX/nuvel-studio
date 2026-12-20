@echo off
rem SPDX-License-Identifier: GPL-3.0-only
cd /d "%~dp0"
powershell.exe -NoProfile -File "%~dp0build_rust_windows.ps1"
exit /b %errorlevel%
