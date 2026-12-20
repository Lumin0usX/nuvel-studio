#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
if [[ $# -ne 1 ]]; then
    printf '%s\n' 'Open Settings in the installed NÜVEL Studio app and choose Uninstall app.' >&2
    exit 1
fi
exec "$1/Contents/MacOS/nuvel-studio" --uninstall
