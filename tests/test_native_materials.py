# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

from dependency_audit import digest
from native_materials import binary_identity, inventory, stage_materials, verify_candidate


class NativeMaterialsTests(unittest.TestCase):
    def fixture(self, root):
        candidate = root / 'candidate'; candidate.mkdir()
        # Header-only fixtures are inventoried, never executed or called compliant.
        binary = candidate / 'engine'
        binary.write_bytes(b'\xcf\xfa\xed\xfe' + struct.pack('<I', 0x100000c) + bytes(56))
        source = root / 'materials'; source.mkdir()
        for name in ('source.tar', 'LICENSE', 'build.txt', 'review.txt'):
            (source / name).write_text('fixture: not real source or a legal approval')
        component = dict(name='fixture', version='1', license='MIT', provenance='fixture only',
            redistribution_basis='fixture only', notice='LICENSE', source='source.tar',
            build_instructions='build.txt', review='review.txt', source_obligation='required', artifacts={'engine': digest(binary)})
        manifest = dict(schema=1, target='macos-arm64', components=[component],
            files={p.name: digest(p) for p in source.iterdir()})
        (source / 'manifest.json').write_text(json.dumps(manifest))
        return candidate, source, manifest

    def test_inventory_finds_native_file_without_suffix_and_embedded_containers(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary); candidate, source, _ = self.fixture(root)
            (candidate / 'base_library.zip').write_bytes(b'container fixture')
            report = inventory(candidate)
            self.assertEqual({f['path'] for f in report['files']}, {'engine', 'base_library.zip'})
            self.assertEqual(next(f for f in report['files'] if f['path'] == 'engine')['identity']['architecture'], 'arm64')
            self.assertTrue(all('UNVERIFIED' in f['status'] for f in report['files']))

    def test_pe_x64_is_read_without_external_tools(self):
        with tempfile.TemporaryDirectory() as temporary:
            p = Path(temporary) / 'tool.exe'; header = bytearray(80)
            header[:2] = b'MZ'; struct.pack_into('<I', header, 60, 64)
            header[64:70] = b'PE\0\0\x64\x86'; p.write_bytes(header)
            self.assertEqual(binary_identity(p), dict(format='PE', architecture='x64'))

    def test_all_native_files_need_exact_reviewed_input_hashes(self):
        for fault in (None, 'changed', 'extra', 'duplicate'):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary); candidate, source, manifest = self.fixture(root)
                if fault == 'changed':
                    (candidate / 'engine').write_bytes(b'changed')
                elif fault == 'extra':
                    (candidate / 'unreviewed.dll').write_bytes(b'unidentified DLL')
                elif fault == 'duplicate':
                    manifest['components'].append(manifest['components'][0])
                    (source / 'manifest.json').write_text(json.dumps(manifest))
                report = root / 'candidate-report.json'
                if fault:
                    with self.assertRaises(RuntimeError):
                        verify_candidate(candidate, source, report)
                else:
                    self.assertEqual(len(verify_candidate(candidate, source, report)['files']), 1)
                self.assertTrue(report.is_file())

    def test_missing_notices_source_hashes_review_or_wrong_target_stop_staging(self):
        for fault in ('notice', 'source', 'hash', 'review', 'target', 'unlisted', 'escape'):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary); _, source, manifest = self.fixture(root)
                if fault in ('notice', 'source', 'review'):
                    del manifest['components'][0][fault]
                elif fault == 'hash':
                    (source / 'LICENSE').write_text('tampered')
                elif fault == 'target':
                    manifest['target'] = 'windows-x64'
                elif fault == 'unlisted':
                    (source / 'extra').write_text('not hashed')
                else:
                    manifest['components'][0]['source'] = '../outside'
                (source / 'manifest.json').write_text(json.dumps(manifest))
                with patch.dict('os.environ', {'NUVEL_NATIVE_MATERIALS': str(source)}), self.assertRaises(RuntimeError):
                    stage_materials(root / 'staged', 'macos-arm64')
                self.assertFalse((root / 'staged').exists())

    def test_valid_evidence_is_delivered_and_missing_environment_has_no_fallback(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary); _, source, _ = self.fixture(root)
            with patch.dict('os.environ', {'NUVEL_NATIVE_MATERIALS': str(source)}):
                staged = stage_materials(root / 'staged', 'macos-arm64')
            self.assertEqual(digest(staged / 'source.tar'), digest(source / 'source.tar'))
        with patch.dict('os.environ', {}, clear=True), self.assertRaisesRegex(RuntimeError, 'NUVEL_NATIVE_MATERIALS'):
            stage_materials(Path('must-not-be-created'), 'macos-arm64')

    def test_inventory_rejects_external_symlinks(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary); candidate, source, _ = self.fixture(root)
            (candidate / 'outside').symlink_to(source)
            with self.assertRaisesRegex(RuntimeError, 'escapes'):
                inventory(candidate)

    def test_source_disposition_does_not_impose_source_on_notice_only_sdk_or_waive_copyleft(self):
        for license in ('LicenseRef-Proprietary-SDK', 'LGPL-2.1-or-later'):
            with self.subTest(license=license), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary); _, source, manifest = self.fixture(root)
                component = manifest['components'][0]
                component.update(license=license, source_obligation='not-required')
                del component['source']
                (source / 'manifest.json').write_text(json.dumps(manifest))
                with patch.dict('os.environ', {'NUVEL_NATIVE_MATERIALS': str(source)}):
                    if license.startswith('LGPL'):
                        with self.assertRaisesRegex(RuntimeError, 'Copyleft'):
                            stage_materials(root / 'staged', 'macos-arm64')
                    else:
                        self.assertTrue(stage_materials(root / 'staged', 'macos-arm64').is_dir())


if __name__ == '__main__':
    unittest.main()
