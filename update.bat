@echo off
rem SPDX-License-Identifier: GPL-3.0-only
setlocal
cd /d "%~dp0"
cargo run --locked --release -- --update-source "%CD%" %*
if errorlevel 1 exit /b %errorlevel%
if /i "%~1"=="--check" exit /b 0
call "%~dp0build_windows.bat"
exit /b %errorlevel%
