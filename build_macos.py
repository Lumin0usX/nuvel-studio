# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Build on an Apple Silicon Mac; no cross-compilation from Windows."""
from pathlib import Path
import os
import plistlib
import subprocess
import sys
import shutil
import unicodedata
from datetime import datetime


def main():
    from check_macos import main as preflight
    preflight()
    from ffmpeg_distribution import (selected_bundle, verify_media, stage_runtime, release_build,
                                     stage_local_runtime, LOCAL_BUILD_NOTICE)
    release = release_build()
    if release:
        ffmpeg, ffmpeg_source, _ = selected_bundle('macos-arm64')
        verify_media(ffmpeg, 'macos-arm64')
    else:
        print('Personal build for this Mac: using the FFmpeg installed by pip. Not for redistribution.', flush=True)
    import PyInstaller.__main__
    project = Path(__file__).resolve().parent
    # A fresh output directory preserves previous builds.
    output = project / 'dist' / datetime.now().strftime('%Y%m%d-%H%M%S-%f')
    staging = output / 'build-input'
    staging.mkdir(parents=True)
    if release:
        ffmpeg_arguments = stage_runtime(ffmpeg, staging / 'ffmpeg-runtime', ':')
    else:
        ffmpeg_arguments = stage_local_runtime(staging / 'ffmpeg-runtime', ':', 'macos-arm64')
    from app_version import VERSION, DISPLAY_NAME
    if not release:
        from build_gallery_tool import local_engine
        gallery_data = local_engine(staging, ':')
    else:
        # Personal builds use gallery-dl from this project's environment instead of
        # bundling it; the bundled engine is subject to the release license review.
        from build_gallery_tool import build_tool
        gallery, gallery_source = build_tool(output)
        gallery_data = ['--add-binary', str(gallery) + ':bin',
                        '--add-data', str(gallery_source) + ':third-party/gallery-dl']
    from native_materials import stage_materials, verify_candidate, inventory
    release_data = []
    if release:
        native_source = stage_materials(staging / 'native-materials', 'macos-arm64')
        release_data = ['--add-data', str(ffmpeg_source) + ':third-party/ffmpeg/source',
                        '--add-data', str(ffmpeg.parent / 'manifest.json') + ':third-party/ffmpeg',
                        '--add-data', str(native_source) + ':third-party/native']
    PyInstaller.__main__.run([
        str(project / 'nuvel_studio.py'), '--name', DISPLAY_NAME,
        '--windowed', '--onedir', '--target-arch', 'arm64',
        '--osx-bundle-identifier', 'local.nuvelstudio.app',
        '--icon', str(project / 'assets/branding/app-icon.icns'),
        '--distpath', str(output), '--workpath', str(output / 'work'),
        '--specpath', str(output),
        '--add-data', str(project / 'assets') + ':assets',
        '--add-data', str(project / 'ui') + ':ui',
        *ffmpeg_arguments,
        *gallery_data,
        *release_data,
        '--collect-all', 'yt_dlp', '--collect-all', 'yt_dlp_ejs',
        '--collect-all', 'curl_cffi', '--collect-all', 'certifi',
        '--collect-all', 'webview', '--hidden-import', 'webview.platforms.cocoa',
        '--exclude-module', 'gallery_dl',  # gallery-dl is a separate external CLI
        '--exclude-module', 'imageio_ffmpeg',  # do not collect its GPL binary
        '--exclude-module', 'PyInstaller',  # build utilities are not bootloader runtime files
        '--exclude-module', 'yt_dlp.__pyinstaller',
        '--collect-all', 'PIL',
        '--copy-metadata', 'yt-dlp',
    ])
    app = output / (DISPLAY_NAME + '.app')
    # codesign identifies the main executable using macOS's decomposed filename
    # form. A composed Ü on disk can be sealed as nested code and then change
    # during signing. Rename through a distinct path so APFS stores the NFD form.
    executable_name = unicodedata.normalize('NFD', DISPLAY_NAME)
    executable = app / 'Contents/MacOS' / DISPLAY_NAME
    temporary_executable = executable.with_name('.studio-main-renaming')
    executable.rename(temporary_executable)
    temporary_executable.rename(executable.with_name(executable_name))
    info_path = app / 'Contents/Info.plist'
    with info_path.open('rb') as stream:
        info = plistlib.load(stream)
    info.update(CFBundleVersion=VERSION, CFBundleShortVersionString=VERSION,
                CFBundleName=DISPLAY_NAME, CFBundleDisplayName=DISPLAY_NAME,
                CFBundleExecutable=executable_name)
    with info_path.open('wb') as stream:
        plistlib.dump(info, stream)
    from update_installer import write_marker
    write_marker(app, 'macos-arm64')
    for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md'):
        shutil.copy2(project / name, app / 'Contents/Resources' / name)
    if release:
        verify_candidate(app, native_source, output / 'native-pre-sign.json')
    else:
        (app / 'Contents/Resources/LOCAL-BUILD.txt').write_text(LOCAL_BUILD_NOTICE, encoding='utf-8')
    from macos_distribution import sign_bundle
    sign_bundle(app)
    # The inventory includes the code-signature resources and is itself a
    # signed resource. Its file list excludes only its own path.
    from app_uninstall import write_inventory
    write_inventory(app, 'macos-arm64')
    sign_bundle(app)
    # Signing changes Mach-O hashes. Keep the final inventory outside the sealed
    # bundle: embedding its own executable hash would create a circular seal.
    import json
    (output / 'native-final.json').write_text(json.dumps(inventory(app), ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    verify_media(app / 'Contents/Frameworks/bin/ffmpeg', 'macos-arm64')
    if os.environ.get('CI'):
        from macos_distribution import verify_app, archive_bundle
        verify_app(app)
        archive_bundle(app, output / 'NUVEL-Studio-macOS-arm64.zip')
        print('Verified macOS release archive:', output / 'NUVEL-Studio-macOS-arm64.zip')
        return
    from macos_distribution import publish_build
    installed = publish_build(project, app)
    print('Build complete. Verified through macOS LaunchServices:', installed)
    print('Open ' + installed.name + ' in the project folder. No Terminal is needed.')
    if not os.environ.get('CI'):
        subprocess.run(['/usr/bin/open', '-R', str(installed)], check=False)
    print('This local build is ad-hoc signed, not notarized for public distribution.')


if __name__ == '__main__':
    main()
