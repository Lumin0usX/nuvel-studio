#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
exec "$(dirname "$0")/build_rust_macos.command" "$@"
