# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""One-step isolated Windows build; only a verified bundle replaces the current app."""
import argparse
import os
from datetime import datetime
from pathlib import Path
import platform
import shutil
import struct
import subprocess
import sys
import venv


PROJECT = Path(__file__).resolve().parent


def check_python():
    if sys.platform != 'win32' or struct.calcsize('P') != 8 or platform.machine().lower() not in ('amd64', 'x86_64'):
        raise RuntimeError('Build on Windows using 64-bit x64 Python.')
    if sys.version_info < (3, 10):
        raise RuntimeError('Python 3.10 or newer is required to build the application.')


def prepare():
    environment = PROJECT / '.venv-windows-build'
    # Repair/create our generated build environment without touching the user's Python packages.
    venv.EnvBuilder(with_pip=True).create(environment)
    python = environment / 'Scripts/python.exe'
    subprocess.run([str(python), '-m', 'pip', 'install', '--upgrade', '-r', str(PROJECT / 'requirements.txt'),
                    'pyinstaller>=6.16,<7'], cwd=PROJECT, check=True)
    subprocess.run([str(python), str(PROJECT / 'build_windows.py'), '--run-build'], cwd=PROJECT, check=True)


def build():
    import webview  # noqa: F401 - fail before building if the native bridge is missing
    import webview.platforms.edgechromium  # noqa: F401 - validate the bundled .NET bridge
    from Microsoft.Web.WebView2.Core import CoreWebView2Environment
    if not CoreWebView2Environment.GetAvailableBrowserVersionString():
        raise RuntimeError('Microsoft Edge WebView2 Runtime is required.')
    from ffmpeg_distribution import (selected_bundle, verify_media, stage_runtime, release_build,
                                     stage_local_runtime, LOCAL_BUILD_NOTICE)
    release = release_build()
    if release:
        ffmpeg_input, ffmpeg_source, _ = selected_bundle('windows-x64')
        verify_media(ffmpeg_input, 'windows-x64')
    else:
        print('Personal build for this PC: using the FFmpeg installed by pip. Not for redistribution.', flush=True)
    import PyInstaller.__main__
    for filename in ('index.html', 'studio.css', 'i18n.js', 'studio.js', 'theme.js', 'appearance.js', 'fonts.js', 'fonts.css', 'font-catalog.js'):
        if not (PROJECT / 'ui' / filename).is_file():
            raise RuntimeError('A required UI resource is missing: ' + filename)
    from font_assets import check_font_assets
    check_font_assets()
    from branding import check_brand_assets
    check_brand_assets()
    output = PROJECT / 'dist' / datetime.now().strftime('windows-%Y%m%d-%H%M%S-%f')
    staging = output / 'build-input'
    staging.mkdir(parents=True)
    ffmpeg_runtime = staging / 'ffmpeg-runtime'
    if release:
        ffmpeg_arguments = stage_runtime(ffmpeg_input, ffmpeg_runtime, ';')
    else:
        ffmpeg_arguments = stage_local_runtime(ffmpeg_runtime, ';', 'windows-x64')
    ffmpeg = ffmpeg_runtime / 'ffmpeg.exe'
    subprocess.run([str(ffmpeg), '-version'], check=True, capture_output=True, timeout=10,
                   creationflags=subprocess.CREATE_NO_WINDOW)
    from app_version import VERSION, DISPLAY_NAME, version_tuple
    if not release:
        from build_gallery_tool import local_engine
        gallery_data = local_engine(staging, ';')
    else:
        # Personal builds use gallery-dl from this project's environment instead of
        # bundling it; the bundled engine is subject to the release license review.
        from build_gallery_tool import build_tool
        gallery, gallery_source = build_tool(output)
        gallery_data = ['--add-binary', str(gallery) + ';bin',
                        '--add-data', str(gallery_source) + ';third-party/gallery-dl']
    from native_materials import stage_materials, verify_candidate
    release_data = []
    if release:
        native_source = stage_materials(staging / 'native-materials', 'windows-x64')
        release_data = ['--add-data', str(ffmpeg_source) + ';third-party/ffmpeg/source',
                        '--add-data', str(ffmpeg_input.parent / 'manifest.json') + ';third-party/ffmpeg',
                        '--add-data', str(native_source) + ';third-party/native']
    version = staging / 'version.txt'
    numeric = repr((*version_tuple(VERSION), 0))
    version.write_text("VSVersionInfo(ffi=FixedFileInfo(filevers=" + numeric + ", prodvers=" + numeric +
                       ", mask=0x3f, flags=0, OS=0x40004, fileType=1, subtype=0, date=(0,0)), "
                       "kids=[StringFileInfo([StringTable('040904B0', [StringStruct('ProductName', '" + DISPLAY_NAME + "'), "
                       "StringStruct('FileDescription', '" + DISPLAY_NAME + "'), "
                       "StringStruct('FileVersion', '" + VERSION + "'), StringStruct('ProductVersion', '" + VERSION +
                       "')])]), VarFileInfo([VarStruct('Translation', [1033,1200])])])", encoding='utf-8')
    PyInstaller.__main__.run([
        str(PROJECT / 'desktop_launcher.py'), '--name', DISPLAY_NAME, '--windowed', '--onedir', '--noupx',
        '--icon', str(PROJECT / 'assets/branding/app-icon.ico'),
        '--distpath', str(output), '--workpath', str(output / 'work'), '--specpath', str(output),
        '--add-data', str(PROJECT / 'assets') + ';assets', '--add-data', str(PROJECT / 'ui') + ';ui',
        *ffmpeg_arguments,
        *gallery_data, '--version-file', str(version),
        *release_data,
        '--collect-all', 'yt_dlp', '--collect-all', 'yt_dlp_ejs', '--collect-all', 'curl_cffi',
        '--collect-all', 'certifi', '--collect-all', 'webview', '--collect-all', 'pythonnet',
        '--collect-all', 'clr_loader', '--hidden-import', 'webview.platforms.winforms',
        '--hidden-import', 'webview.platforms.edgechromium', '--collect-all', 'PIL',
        '--copy-metadata', 'yt-dlp', '--exclude-module', 'gallery_dl', '--exclude-module', 'imageio_ffmpeg',
        '--exclude-module', 'PyInstaller', '--exclude-module', 'yt_dlp.__pyinstaller',
        '--exclude-module', 'tkinter', '--exclude-module', 'PyQt5', '--exclude-module', 'PyQt6',
        '--exclude-module', 'PySide2', '--exclude-module', 'PySide6',
    ])
    bundle = output / DISPLAY_NAME
    for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md'):
        shutil.copy2(PROJECT / name, bundle / name)
    if release:
        verify_candidate(bundle, native_source, output / 'native-final.json')
    else:
        (bundle / 'LOCAL-BUILD.txt').write_text(LOCAL_BUILD_NOTICE, encoding='utf-8')
    verify_media(bundle / '_internal/bin/ffmpeg.exe', 'windows-x64')
    from update_installer import write_marker
    from app_uninstall import write_inventory
    write_marker(bundle, 'windows-x64')
    write_inventory(bundle, 'windows-x64')
    if os.environ.get('CI'):
        from windows_distribution import verify_app, archive_bundle
        verify_app(bundle)
        archive_bundle(bundle, output / 'NUVEL-Studio-Windows-x64.zip')
        print('Verified Windows release archive:', output / 'NUVEL-Studio-Windows-x64.zip')
        return
    from windows_distribution import publish_build
    executable = publish_build(PROJECT, bundle)
    if not os.environ.get('CI'):
        try:
            subprocess.run(['explorer.exe', '/select,', str(PROJECT / (DISPLAY_NAME + '.lnk'))], check=False)
        except OSError:
            pass  # Revealing the shortcut is optional; publication already succeeded.
    print('Build complete. Verified native interface without a console:', executable)
    print('Open the ' + DISPLAY_NAME + ' shortcut in the project folder.')


def main(argv=None):
    parser = argparse.ArgumentParser(description='Build the Windows desktop application.')
    parser.add_argument('--run-build', action='store_true', help=argparse.SUPPRESS)
    parser.add_argument('--check', action='store_true', help='Check build Python without installing or building.')
    args = parser.parse_args(argv)
    try:
        check_python()
        if args.check:
            print('Windows build Python: OK. No files were changed.')
        elif args.run_build:
            build()
        else:
            prepare()
        return 0
    except Exception as exc:
        print('Windows build stopped: ' + str(exc), file=sys.stderr)
        print('The existing app and shortcut were kept unless a new build passed all checks.', file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print('Windows build interrupted. The previous app was kept.', file=sys.stderr)
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
