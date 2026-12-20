#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

set -euo pipefail
project="$(cd -- "$(dirname -- "$0")" && pwd)"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
base="$data/nuvel-studio"
destination="$base/NÜVEL Studio"
launcher="$data/applications/nuvel-studio.desktop"
if [[ -e "$destination" || -L "$destination" || -e "$launcher" || -L "$launcher" ]]; then
    printf '%s\n' 'NÜVEL Studio is already installed. Use its updater or uninstall it first.' >&2
    exit 1
fi
cd "$project"
if [[ -n "${NUVEL_QML:-}" ]]; then
    cargo build --locked --release
else
    cargo build --locked --release --features desktop
fi
mkdir -p "$base" "$data/applications"
stage="$(mktemp -d "$base/.install-XXXXXX")"
launcher_stage="$(mktemp "$data/applications/.nuvel-XXXXXX.desktop")"
cleanup() { rm -rf -- "$stage"; rm -f -- "$launcher_stage"; }
trap cleanup EXIT
package="$stage/NÜVEL Studio"
mkdir "$package"
cp "$project/build/rust-studio/release/nuvel-studio" "$package/nuvel-studio"
cp -R "$project/ui" "$package/ui"
cp "$project/assets/branding/app-icon-1024.png" "$package/icon.png"
"$package/nuvel-studio" --seal-install "$package"
"$package/nuvel-studio" --verify-install
desktop_quote() {
    local value="${1//\\/\\\\}"
    value="${value//\"/\\\"}"
    value="${value//\$/\\\$}"
    value="${value//\`/\\\`}"
    value="${value//%/%%}"
    printf '"%s"' "$value"
}
{
    printf '%s\n' '[Desktop Entry]' 'Type=Application' 'Name=NÜVEL Studio' 'Comment=Download video, audio and images'
    printf 'Exec=/usr/bin/env'
    for key in NUVEL_QML NUVEL_ENGINE_DIR LD_LIBRARY_PATH QML_IMPORT_PATH QTWEBENGINEPROCESS_PATH QTWEBENGINE_RESOURCES_PATH; do
        if [[ -n "${!key:-}" ]]; then printf ' '; desktop_quote "$key=${!key}"; fi
    done
    printf ' '; desktop_quote "$destination/nuvel-studio"; printf '\n'
    printf 'Icon=%s\n' "$destination/icon.png"
    printf 'X-Nuvel-Installation=%s\n' "$destination/nuvel-studio"
    printf '%s\n' 'Terminal=false' 'Categories=AudioVideo;'
} > "$launcher_stage"
chmod 644 "$launcher_stage"
if command -v desktop-file-validate >/dev/null; then desktop-file-validate "$launcher_stage"; fi
mv -T --no-clobber -- "$package" "$destination"
if [[ -e "$package" ]]; then printf '%s\n' 'Installation folder appeared during setup.' >&2; exit 1; fi
mv -T --no-clobber -- "$launcher_stage" "$launcher"
if [[ -e "$launcher_stage" ]]; then
    mv -T --no-clobber -- "$destination" "$package"
    printf '%s\n' 'A desktop entry appeared during setup.' >&2
    exit 1
fi
printf 'Installed NÜVEL Studio at %s\n' "$destination"
