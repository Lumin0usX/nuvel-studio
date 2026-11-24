# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Package the external image engine only after its license combination clears review."""
from importlib.metadata import distribution
from pathlib import Path
import shutil
import subprocess
import sys

from dependency_audit import digest


def license_evidence():
    """Inspect installed terms without importing either engine or network code.

    There is deliberately no environment-variable waiver. A different version,
    upstream permission or packaging boundary needs a reviewed implementation.
    """
    packages = []
    for name in ('gallery-dl', 'requests'):
        package = distribution(name)
        notices = []
        for item in package.files or []:
            if item.name.upper() in ('LICENSE', 'COPYING', 'NOTICE'):
                path = Path(package.locate_file(item))
                notices.append(dict(path=str(item), sha256=digest(path)))
        packages.append(dict(name=name, version=package.version,
            license=package.metadata.get('License-Expression') or package.metadata.get('License'),
            notices=notices))
    return dict(packages=packages, integration='Imports inside one PyInstaller executable',
                status='BLOCKED: no verified permission/compatible combination implemented')


def verify_licenses():
    evidence = license_evidence()
    gallery, requests = evidence['packages']
    pair = f"gallery-dl {gallery['version']} ({gallery['license']}) + requests {requests['version']} ({requests['license']})"
    if gallery['license'] == 'GPL-2.0-only' and requests['license'] == 'Apache-2.0':
        reason = 'GPLv2-only/Apache-2.0 compatibility is unresolved; no applicable upstream exception has been verified.'
    else:
        reason = 'This changed dependency/license combination has not been reviewed.'
    raise RuntimeError('Image-engine redistribution BLOCKED: ' + pair + '. ' + reason +
                       ' See legal/LICENSE-RESOLUTION.md. Subprocess isolation of the GUI is not a waiver.')


def verify_tool(executable):
    """Keep native loader diagnostics visible when the isolated engine cannot start."""
    result = subprocess.run([str(executable), '--config-ignore', '--list-modules'], capture_output=True,
                            text=True, encoding='utf-8', errors='replace', timeout=60,
                            creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    if result.returncode or not result.stdout.strip():
        details = result.stderr.strip() or result.stdout.strip() or 'No extractor output was returned.'
        raise RuntimeError('The packaged image-post engine failed its CLI test '
                           f'(exit code {result.returncode}):\n{details}')


def local_engine(staging, separator):
    """Point a personal build at gallery-dl in the environment running this build.

    Nothing is bundled, so the release-only license review does not apply.
    """
    import json
    from image_download import LOCAL_ENGINE
    executable = shutil.which('gallery-dl', path=str(Path(sys.executable).parent))
    if not executable:
        raise RuntimeError('gallery-dl is missing from the build environment. Run the installer again.')
    record = Path(staging) / LOCAL_ENGINE
    record.write_text(json.dumps(dict(gallery=str(Path(executable).resolve()))), encoding='utf-8')
    verify_tool(executable)
    return ['--add-data', str(record) + separator + '.']


def build_tool(output):
    verify_licenses()  # stop before importing/freezing or creating candidate files
    import gallery_dl
    import PyInstaller.__main__
    source = Path(gallery_dl.__file__).resolve().parent
    work = Path(output) / 'gallery-build'
    work.mkdir(parents=True)
    entry = work / 'gallery_cli.py'
    entry.write_text('import gallery_dl\nif __name__ == "__main__":\n    raise SystemExit(gallery_dl.main())\n', encoding='utf-8')
    args = [str(entry), '--name', 'gallery-dl', '--console', '--onefile', '--noupx',
            '--distpath', str(work / 'dist'), '--workpath', str(work / 'work'), '--specpath', str(work),
            '--collect-all', 'gallery_dl', '--collect-all', 'certifi', '--collect-all', 'requests',
            '--copy-metadata', 'gallery-dl']
    if sys.platform == 'darwin':
        args.extend(['--target-arch', 'arm64'])
    PyInstaller.__main__.run(args)
    executable = work / 'dist' / ('gallery-dl.exe' if sys.platform == 'win32' else 'gallery-dl')
    verify_tool(executable)
    notices = work / 'gallery-dl-source'
    shutil.copytree(source, notices / 'gallery_dl', ignore=shutil.ignore_patterns('__pycache__', '*.pyc'))
    metadata = distribution('gallery-dl')
    for item in metadata.files:
        if str(item).endswith('/licenses/LICENSE'):
            shutil.copy2(metadata.locate_file(item), notices / 'LICENSE')
    (notices / 'BUILD.txt').write_text('gallery-dl ' + metadata.version + '\n'
        'Upstream: https://github.com/mikf/gallery-dl\n'
        'Separate CLI built with PyInstaller --console --onefile --collect-all gallery_dl '
        '--collect-all certifi --collect-all requests --copy-metadata gallery-dl\n'
        'Entry: import gallery_dl; gallery_dl.main()\n', encoding='utf-8')
    return executable, notices
