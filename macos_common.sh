#!/bin/bash
# Shared setup; compatible with macOS /bin/bash 3.2.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
PROJECT_DIR="$PWD"
VENV_PYTHON="$PROJECT_DIR/.venv-macos/bin/python"
fail() { printf '\nERROR: %s\n' "$*" >&2; exit 1; }
# Pinned uv release used only when no suitable Python is installed.
# https://github.com/astral-sh/uv/releases/tag/0.13.6
UV_VERSION=0.13.6
UV_SHA256=60fbd5c8a1ed681845eea28d9d622fcde03c51e91a43465b64a1e17db1ed3472
PRIVATE_PYTHON="$PROJECT_DIR/.python-macos"
if [[ "$(uname -s)" != Darwin ]]; then
    fail "Run this script on macOS Apple Silicon. Windows uses start.bat."
fi
choose_python() {
    local candidate
    for candidate in "${NUVEL_PYTHON:-}" \
        /Library/Frameworks/Python.framework/Versions/3.13/bin/python3 \
        /Library/Frameworks/Python.framework/Versions/3.12/bin/python3 \
        /Library/Frameworks/Python.framework/Versions/3.14/bin/python3 \
        /Library/Frameworks/Python.framework/Versions/3.15/bin/python3 \
        /opt/homebrew/bin/python3 python3; do
        [[ -n "$candidate" ]] || continue
        if command -v "$candidate" >/dev/null 2>&1 && "$candidate" -c \
            'import sys,platform; assert sys.version_info >= (3,12); assert platform.machine() == "arm64"' >/dev/null 2>&1; then
            BASE_PYTHON="$candidate"
            return
        fi
    done
    bootstrap_python
}
# One-click setup: download a private Python for this project instead of asking
# the person to install one. The archive must match the pinned checksum.
bootstrap_python() {
    [[ "$(uname -m)" == arm64 ]] || fail "NÜVEL Studio needs a Mac with Apple silicon. Open this from a native Terminal, not Rosetta."
    local uv="$PRIVATE_PYTHON/uv-aarch64-apple-darwin/uv"
    if [[ ! -x "$uv" ]]; then
        printf 'Python 3.12 or newer was not found. Downloading a private copy for NÜVEL Studio (one time)...\n'
        mkdir -p "$PRIVATE_PYTHON"
        local archive="$PRIVATE_PYTHON/uv.tar.gz"
        /usr/bin/curl -fL --proto '=https' --tlsv1.2 -o "$archive" \
            "https://github.com/astral-sh/uv/releases/download/$UV_VERSION/uv-aarch64-apple-darwin.tar.gz" \
            || fail "Could not download Python. Check the internet connection, then open this again."
        if [[ "$(/usr/bin/shasum -a 256 "$archive" | cut -d' ' -f1)" != "$UV_SHA256" ]]; then
            rm -f "$archive"
            fail "The Python download did not match its expected checksum, so it was not used."
        fi
        /usr/bin/tar -xzf "$archive" -C "$PRIVATE_PYTHON"
        rm -f "$archive"
    fi
    UV_PYTHON_INSTALL_DIR="$PRIVATE_PYTHON/python" "$uv" python install 3.13 \
        || fail "Could not install Python. Check the internet connection, then open this again."
    BASE_PYTHON="$(UV_PYTHON_INSTALL_DIR="$PRIVATE_PYTHON/python" "$uv" python find --python-preference only-managed 3.13)" \
        || fail "The private Python could not be found after installation."
}
# Install or refresh dependencies only when they are missing or requirements.txt changed.
ensure_environment() {
    if [[ -x "$VENV_PYTHON" ]] && "$VENV_PYTHON" "$PROJECT_DIR/environment_check.py"; then
        return
    fi
    printf 'Preparing NÜVEL Studio. This happens once per update and needs the internet.\n\n'
    /bin/bash "$PROJECT_DIR/install_macos.command"
}
require_environment() {
    [[ -x "$VENV_PYTHON" ]] || fail "Run install_macos.command first."
    "$VENV_PYTHON" "$PROJECT_DIR/check_macos.py"
}
