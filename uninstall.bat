@echo off
rem SPDX-License-Identifier: GPL-3.0-only
rem Windows blocks local scripts by default; this applies to this process only.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall_windows.ps1" %*
set "NUVEL_EXIT=%errorlevel%"
if "%~1"=="" pause
exit /b %NUVEL_EXIT%
