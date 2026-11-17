# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Inventory candidate bytes and require reviewed native redistribution materials.

No binary execution or downloads. Evidence coverage is not a legal certification.
The inventory is written outside the candidate so signing cannot invalidate it.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import struct

from dependency_audit import digest


def binary_identity(path):
    """Read native format/CPU, including executables without filename suffixes."""
    with Path(path).open('rb') as stream:
        header = stream.read(64)
        if header.startswith(b'MZ'):
            if len(header) < 64:
                raise RuntimeError('Truncated PE header: ' + str(path))
            stream.seek(struct.unpack_from('<I', header, 60)[0])
            pe = stream.read(6)
            if pe[:4] != b'PE\0\0' or len(pe) != 6:
                raise RuntimeError('Invalid PE header: ' + str(path))
            machine = struct.unpack_from('<H', pe, 4)[0]
            return dict(format='PE', architecture={0x8664: 'x64', 0x14c: 'x86', 0xaa64: 'arm64'}.get(machine, hex(machine)))
        if header[:4] in (b'\xcf\xfa\xed\xfe', b'\xfe\xed\xfa\xcf', b'\xce\xfa\xed\xfe', b'\xfe\xed\xfa\xce'):
            endian = '<' if header[0] in (0xcf, 0xce) else '>'
            cpu = struct.unpack_from(endian + 'I', header, 4)[0]
            return dict(format='Mach-O', architecture={0x100000c: 'arm64', 0x1000007: 'x64', 7: 'x86'}.get(cpu, hex(cpu)))
        if header[:4] in (b'\xca\xfe\xba\xbe', b'\xbe\xba\xfe\xca', b'\xca\xfe\xba\xbf', b'\xbf\xba\xfe\xca'):
            return dict(format='Mach-O', architecture='universal-unverified')
        if header.startswith(b'\x7fELF'):
            return dict(format='ELF', architecture='unverified')
    return None


def inventory(root):
    root = Path(root).resolve()
    records = []
    for path in sorted(root.rglob('*')):
        if path.is_symlink():
            if not path.resolve().is_relative_to(root):
                raise RuntimeError('Candidate symlink escapes bundle: ' + str(path))
            continue  # target bytes are inventoried once
        if not path.is_file():
            continue
        identity = binary_identity(path)
        frozen = path.suffix.lower() in ('.pyz', '.pyc', '.pyd', '.dll', '.dylib', '.so', '.exe')
        container = path.suffix.lower() == '.zip' and 'third-party' not in path.relative_to(root).parts
        if identity or frozen or container:
            records.append(dict(path=path.relative_to(root).as_posix(), sha256=digest(path),
                size=path.stat().st_size, identity=identity or dict(format='frozen-or-unidentified', architecture='unverified'),
                status='UNVERIFIED: identity/license/source provenance must be reviewed'))
    return dict(schema=1, files=records, scope='Candidate native files and frozen containers; not an expanded Python/vendor SBOM')


def material_file(root, name, hashes):
    if (not isinstance(name, str) or not name or '\\' in name or ':' in name
            or Path(name).is_absolute() or '..' in Path(name).parts):
        raise RuntimeError('Invalid compliance material path')
    path = root / name
    if (path.is_symlink() or not path.resolve().is_relative_to(root.resolve()) or not path.is_file()
            or hashes.get(name) != digest(path)):
        raise RuntimeError('Missing or hash-mismatched compliance material: ' + name)
    if not path.stat().st_size:
        raise RuntimeError('Empty compliance material: ' + name)
    return path


def stage_materials(destination, target):
    """Deliver hashed sources/notices before freezing/signing, on either OS."""
    selected = os.environ.get('NUVEL_NATIVE_MATERIALS')
    if not selected:
        raise RuntimeError('Native redistribution BLOCKED: set NUVEL_NATIVE_MATERIALS to reviewed sources/notices. See legal/RELEASING.md.')
    root = Path(selected).expanduser().resolve()
    manifest = json.loads((root / 'manifest.json').read_text(encoding='utf-8'))
    if manifest.get('schema') != 1 or manifest.get('target') != target:
        raise RuntimeError('Native materials target/schema mismatch')
    hashes = manifest.get('files', {})
    for name in hashes:
        material_file(root, name, hashes)
    actual = set()
    for path in root.rglob('*'):
        if path.is_symlink():
            raise RuntimeError('Native materials may not contain symlinks')
        if path.is_file() and path != root / 'manifest.json':
            actual.add(path.relative_to(root).as_posix())
    if actual != set(hashes):
        raise RuntimeError('Every native material must be hashed')
    components = manifest.get('components')
    if not isinstance(components, list) or not components:
        raise RuntimeError('Native component inventory is missing')
    for component in components:
        for field in ('name', 'version', 'license', 'provenance', 'redistribution_basis'):
            if not isinstance(component.get(field), str) or not component[field].strip():
                raise RuntimeError('Native component lacks ' + field)
        for field in ('notice', 'build_instructions', 'review'):
            material_file(root, component.get(field), hashes)
        obligation = component.get('source_obligation')
        if obligation not in ('required', 'not-required'):
            raise RuntimeError('Native source obligation needs an explicit reviewed disposition')
        if obligation == 'not-required' and any(term in component['license'].upper() for term in ('GPL', 'MPL', 'CDDL')):
            raise RuntimeError('Copyleft native components require matching source materials')
        if obligation == 'required' or component.get('source'):
            material_file(root, component.get('source'), hashes)
        if not isinstance(component.get('artifacts'), dict) or not component['artifacts']:
            raise RuntimeError('Native component lacks pre-sign artifact hashes')
    shutil.copytree(root, destination)
    return Path(destination)


def verify_candidate(candidate, materials, report_path):
    report = inventory(candidate)
    Path(report_path).write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    manifest = json.loads((Path(materials) / 'manifest.json').read_text(encoding='utf-8'))
    expected = {}
    for component in manifest['components']:
        for name, sha in component['artifacts'].items():
            if name in expected:
                raise RuntimeError('Duplicate native artifact assignment: ' + name)
            expected[name] = sha
    actual = {item['path']: item['sha256'] for item in report['files']}
    if not actual or expected != actual:
        raise RuntimeError('Native redistribution BLOCKED: candidate bytes differ from reviewed material inventory; see ' + str(report_path))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    report = inventory(args.candidate)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(len(report['files']), 'native/frozen files inventoried; no compliance clearance.')


if __name__ == '__main__':
    main()
