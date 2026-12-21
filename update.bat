@echo off
rem SPDX-License-Identifier: GPL-3.0-only
setlocal
cd /d "%~dp0"
rem Parse this complete block before Git can replace this launcher.
(
    cargo run --locked --release -- --update-source "%CD%" --build %*
    if errorlevel 1 (exit /b 1) else (exit /b 0)
)
