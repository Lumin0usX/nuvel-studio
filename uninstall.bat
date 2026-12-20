@echo off
rem SPDX-License-Identifier: GPL-3.0-only
if "%~1"=="" (
    echo Open Settings in the installed NUVEl Studio app and choose Uninstall app.
    exit /b 1
)
"%~1" --uninstall
exit /b %errorlevel%
