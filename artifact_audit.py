# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Static evidence for a local Mac bundle. Never launch the GUI or publish.

PyInstaller is a build/audit dependency, not a new runtime dependency. Package
metadata and build-environment metadata are deliberately kept separate.
FFmpeg execution requires --probe-engines and an independently trusted input.
"""
import argparse
from collections import Counter
from email.parser import Parser
import dis
import json
from pathlib import Path
import subprocess
import re

from dependency_audit import digest, ffmpeg_evidence

VERSION_FIELDS = {
    'mutagen': 'version', 'PyInstaller': '__version__',
    'gallery_dl.version': '__version__', 'yt_dlp.version': '__version__',
    'requests.__version__': '__version__', 'urllib3._version': '__version__',
    'certifi': '__version__', 'cffi': '__version__',
    'idna.package_data': '__version__', 'charset_normalizer.version': '__version__',
    'PIL._version': '__version__', 'bottle': '__version__',
}


def constant_version(code, field):
    """Read a declared constant without executing potentially untrusted code."""
    matches = set()
    instructions = list(dis.get_instructions(code))
    for previous, current in zip(instructions, instructions[1:]):
        if previous.opname != 'LOAD_CONST' or current.opname != 'STORE_NAME' or current.argval != field:
            continue
        value = previous.argval
        if isinstance(value, tuple) and 2 <= len(value) <= 4 and all(type(n) is int and 0 <= n < 1000000 for n in value):
            value = '.'.join(map(str, value))
        if isinstance(value, str) and re.fullmatch(r'\d+(?:\.\d+){1,3}(?:[a-zA-Z0-9.+-]{0,20})', value):
            matches.add(value)
    return next(iter(matches)) if len(matches) == 1 else None


def inspect_app(app, probe_engines=False):
    from PyInstaller.archive.readers import CArchiveReader, ZlibArchiveReader
    import plistlib
    app = Path(app).resolve()
    with (app / 'Contents/Info.plist').open('rb') as stream:
        info = plistlib.load(stream)
    name = info.get('CFBundleExecutable')
    if not isinstance(name, str) or Path(name).name != name or '\\' in name:
        raise ValueError('Bundle executable must be a filename inside Contents/MacOS.')
    executable = app / 'Contents/MacOS' / name
    if not executable.resolve().is_relative_to(app / 'Contents/MacOS'):
        raise ValueError('Bundle executable escapes Contents/MacOS.')
    report = dict(schema=1, scope='Local existing macOS bundle only; not remote releases or a new build.',
                  product=info.get('CFBundleName'), version=info.get('CFBundleShortVersionString'),
                  executable_sha256=digest(executable), engine_probes_requested=probe_engines,
                  packages=[], archives=[], native=[], ffmpeg=[], notices=[])
    for path in app.rglob('METADATA'):
        if path.is_symlink():
            continue
        metadata = Parser().parsestr(path.read_text(encoding='utf-8', errors='replace'))
        report['packages'].append(dict(name=metadata.get('Name'), version=metadata.get('Version'),
                                       license_expression=metadata.get('License-Expression'),
                                       location=path.relative_to(app).as_posix()))
    for path in [executable, *app.glob('Contents/Frameworks/bin/gallery-dl')]:
        try:
            archive = CArchiveReader(str(path))
            for name in archive.toc:
                if name.endswith('.pyz'):
                    # Fail closed rather than disassembling another Python
                    # version's bytecode with this interpreter's opcode table.
                    pyz = ZlibArchiveReader(archive._filename,
                        archive._start_offset + archive.toc[name][0], check_pymagic=True)
                    modules = sorted(pyz.toc)
                    versions = {}
                    for module, field in VERSION_FIELDS.items():
                        if module in pyz.toc:
                            version = constant_version(pyz.extract(module), field)
                            if version:
                                versions[module] = version
                    report['archives'].append(dict(binary=path.relative_to(app).as_posix(),
                        modules=modules, top_level=dict(Counter(name.split('.')[0] for name in modules)),
                        declared_constant_versions=versions,
                        version_warning='Declared constants/metadata are version evidence, not proof of unmodified source/provenance/license compliance.'))
        except Exception as exc:
            report['archives'].append(dict(binary=path.relative_to(app).as_posix(),
                                           error=type(exc).__name__, status='BLOCKED'))
    for path in app.rglob('*'):
        if not path.is_file() or path.is_symlink():
            continue
        relative = path.relative_to(app).as_posix()
        if any(word in path.name.upper() for word in ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', '-OFL.')):
            report['notices'].append(dict(path=relative, sha256=digest(path)))
        if path.suffix.lower() in ('.so', '.dylib', '.dll', '.exe') or path.name in ('Python', 'ffmpeg', 'gallery-dl'):
            record = dict(path=relative, sha256=digest(path), size=path.stat().st_size)
            result = subprocess.run(['/usr/bin/otool', '-L', str(path)], capture_output=True, text=True, timeout=20)
            record.update(link_probe_exit=result.returncode, linked=result.stdout.splitlines()[1:],
                          license_status='Not inferred from the parent Python wrapper; review exact native component.')
            report['native'].append(record)
        if path.name == 'ffmpeg' or path.name.startswith('ffmpeg-macos-'):
            evidence = (ffmpeg_evidence(path) if probe_engines else
                        dict(sha256=digest(path), status='NOT EXECUTED: use --probe-engines only for trusted binaries.'))
            report['ffmpeg'].append(dict(path=relative, **evidence))
    signature = subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', str(app)],
                               capture_output=True, text=True, timeout=120)
    report['signature'] = dict(exit=signature.returncode, diagnostic=signature.stderr.strip(),
                               meaning='Integrity check only; not notarization, provenance or legal clearance.')
    report['status'] = 'BLOCKED for public binary release; licenses/source/native acceptance need independent review.'
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('app', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--probe-engines', action='store_true', help='Execute FFmpeg -version/-L; only use with independently trusted binaries.')
    args = parser.parse_args()
    report = inspect_app(args.app, args.probe_engines)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print('Local bundle evidence:', len(report['native']), 'native files;', len(report['ffmpeg']),
          'FFmpeg copies;', len(report['notices']), 'notice files. Not distribution clearance.')


if __name__ == '__main__':
    main()
