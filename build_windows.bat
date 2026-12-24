@echo off
rem SPDX-License-Identifier: GPL-3.0-only
cd /d "%~dp0"
rem Windows blocks local scripts by default; this applies to this process only.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build_rust_windows.ps1"
exit /b %errorlevel%
