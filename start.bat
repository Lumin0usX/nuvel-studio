@echo off
rem SPDX-License-Identifier: GPL-3.0-only
setlocal
cd /d "%~dp0"
cargo run --locked --release --features desktop -- %*
exit /b %errorlevel%
