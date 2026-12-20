#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
cargo run --locked --release -- --update-source "$PWD" "$@"
if [[ "${1:-}" != "--check" ]]; then
    exec ./build_rust_macos.command
fi
