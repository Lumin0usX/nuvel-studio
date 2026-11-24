@echo off
rem SPDX-License-Identifier: GPL-3.0-only
rem Copyright © 2026 Lumin0usX
setlocal
cd /d "%~dp0"
set "PYTHONIOENCODING=utf-8"
py -3 -c "import sys; assert sys.version_info >= (3,10)" >nul 2>nul
if not errorlevel 1 goto use_py
python -c "import sys; assert sys.version_info >= (3,10)" >nul 2>nul
if not errorlevel 1 goto use_python
if /i "%~1"=="--check" goto no_python
rem One-click setup: install Python for this Windows user with winget, then
rem use it by full path because this window still has the old PATH.
where winget >nul 2>nul
if errorlevel 1 goto no_python
echo Python 3.10 or newer was not found. Installing Python for this Windows user (one time)...
winget install --exact --id Python.Python.3.13 --scope user --silent --accept-package-agreements --accept-source-agreements
if exist "%LOCALAPPDATA%\Programs\Python\Launcher\py.exe" (
    set NUVEL_PYTHON="%LOCALAPPDATA%\Programs\Python\Launcher\py.exe" -3
    goto run
)
if exist "%LOCALAPPDATA%\Programs\Python\Python313\python.exe" (
    set NUVEL_PYTHON="%LOCALAPPDATA%\Programs\Python\Python313\python.exe"
    goto run
)

:no_python
echo Python 3.10 or newer was not found and could not be installed automatically.
echo Install Python from https://www.python.org/downloads/windows/
echo Enable Add Python to PATH, then try again.
if /i not "%~1"=="--check" pause
exit /b 1

:use_py
set "NUVEL_PYTHON=py -3"
goto run

:use_python
set "NUVEL_PYTHON=python"

:run
title Studio
if /i "%~1"=="--check" goto check
rem Install or refresh dependencies only when missing or requirements.txt changed.
%NUVEL_PYTHON% "%~dp0environment_check.py"
if not errorlevel 1 goto launch
echo Preparing Studio. This happens once per update and needs the internet.
%NUVEL_PYTHON% -m pip install --upgrade -r "%~dp0requirements.txt"
if errorlevel 1 goto install_failed
%NUVEL_PYTHON% "%~dp0environment_check.py" --record

:launch
%NUVEL_PYTHON% "%~dp0nuvel_studio.py"
set "NUVEL_EXIT=%errorlevel%"
if "%NUVEL_EXIT%"=="0" exit /b 0
echo.
echo Studio could not start. See the error above.
echo Run install.bat if a dependency is missing.
pause
exit /b %NUVEL_EXIT%

:install_failed
echo.
echo Studio could not install its dependencies. Check the internet connection, then try again.
pause
exit /b 1

:check
%NUVEL_PYTHON% -c "import glass_app; print('Studio launcher: OK')"
exit /b %errorlevel%
