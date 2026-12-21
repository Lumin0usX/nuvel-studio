#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

set -euo pipefail
cd "$(dirname "$0")"
project="$PWD"
if [[ "$(uname -s)" != Darwin ]]; then
    printf '%s\n' 'Run this builder on macOS.' >&2
    exit 1
fi
if ! command -v cargo >/dev/null; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi
cargo build --locked --release --features desktop --target-dir "$project/build/rust-studio"
mkdir -p "$project/dist"
output="$(mktemp -d "$project/dist/rust-macos-XXXXXX")"
bundle="$output/NÜVEL Studio.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "$project/build/rust-studio/release/nuvel-studio" "$bundle/Contents/MacOS/nuvel-studio"
cp -R "$project/ui" "$bundle/Contents/Resources/ui"
cp "$project/assets/branding/app-icon.icns" "$bundle/Contents/Resources/app-icon.icns"
binary="$project/build/rust-studio/release/nuvel-studio"
"$binary" --stage-engines "$bundle/Contents/Resources/bin"
version="$("$binary" --version | awk '{print $3}')"
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>nuvel-studio</string>
  <key>CFBundleIdentifier</key><string>com.lumin0usx.nuvelstudio.rust</string>
  <key>CFBundleName</key><string>NÜVEL Studio</string>
  <key>CFBundleDisplayName</key><string>NÜVEL Studio</string>
  <key>CFBundleIconFile</key><string>app-icon</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
PLIST
for name in LICENSE THIRD_PARTY_NOTICES.md; do cp "$project/$name" "$bundle/Contents/Resources/$name"; done
if [[ -d "$bundle/Contents/Resources/bin" ]]; then
    for engine in "$bundle/Contents/Resources/bin/"*; do codesign --force --sign - "$engine"; done
fi
codesign --force --sign - "$bundle"
"$project/build/rust-studio/release/nuvel-studio" --seal-install "$bundle"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
"$bundle/Contents/MacOS/nuvel-studio" --verify-install
printf 'Local app: %s\n' "$bundle"
