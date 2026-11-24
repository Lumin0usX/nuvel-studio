#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

set -euo pipefail
source "$(dirname "$0")/macos_common.sh"
choose_python
if [[ ! -d .venv-macos ]]; then
    "$BASE_PYTHON" -m venv .venv-macos
fi
[[ -x "$VENV_PYTHON" ]] || fail "The .venv-macos folder is incomplete. Rename it and run this installer again."
"$VENV_PYTHON" -c 'import platform,sys; assert platform.machine() == "arm64" and sys.version_info >= (3,12), "This environment must use native ARM64 Python 3.12+"'
"$VENV_PYTHON" -m pip install --upgrade pip
"$VENV_PYTHON" -m pip install --upgrade -r requirements.txt
require_environment
"$VENV_PYTHON" "$PROJECT_DIR/environment_check.py" --record
chmod +x start_macos.command build_macos.command install_macos.command update_macos.command
printf '\nBuild environment ready.\n'
