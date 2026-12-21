#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
# Rust starts the freshly fetched builder. The shell never resumes reading a
# script that Git may have replaced while the updater was running.
exec cargo run --locked --release -- --update-source "$PWD" --build "$@"
