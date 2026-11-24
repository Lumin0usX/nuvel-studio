# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""A failed isolated CLI must stop packaging and report the actual loader error."""
import subprocess
import unittest
from unittest.mock import patch

from build_gallery_tool import verify_tool, build_tool, verify_licenses


class GalleryToolAcceptanceTests(unittest.TestCase):
    def test_unresolved_current_combination_blocks_before_any_build_output(self):
        evidence = dict(packages=[dict(version='1.32.17', license='GPL-2.0-only'),
                                  dict(version='2.34.2', license='Apache-2.0')])
        with patch('build_gallery_tool.license_evidence', return_value=evidence), \
                patch('build_gallery_tool.Path.mkdir') as mkdir, \
                self.assertRaisesRegex(RuntimeError, 'no applicable upstream exception'):
            build_tool('must-not-be-created')
        mkdir.assert_not_called()

    def test_version_or_license_change_does_not_implicitly_grant_permission(self):
        evidence = dict(packages=[dict(version='future', license='unknown'),
                                  dict(version='future', license='MIT')])
        with patch('build_gallery_tool.license_evidence', return_value=evidence), \
                self.assertRaisesRegex(RuntimeError, 'has not been reviewed'):
            verify_licenses()

    def test_personal_build_records_the_environment_engine_without_bundling(self):
        import json, tempfile
        from pathlib import Path
        from build_gallery_tool import local_engine
        with tempfile.TemporaryDirectory() as folder, patch('build_gallery_tool.verify_tool') as tool_check, \
                patch('build_gallery_tool.verify_licenses') as release_check:
            arguments = local_engine(folder, ':')
            record = Path(folder) / 'local-engine.json'
            self.assertEqual(arguments, ['--add-data', str(record) + ':.'])
            engine = Path(json.loads(record.read_text(encoding='utf-8'))['gallery'])
            self.assertTrue(engine.is_file())
            tool_check.assert_called_once()
            release_check.assert_not_called()

    def test_loader_failure_exposes_stderr_instead_of_only_a_generic_error(self):
        result = subprocess.CompletedProcess([], 1, '', 'semctl: Operation not permitted\n')
        with patch('build_gallery_tool.subprocess.run', return_value=result):
            with self.assertRaisesRegex(RuntimeError, 'exit code 1.*\nsemctl: Operation not permitted'):
                verify_tool('gallery-dl')

    def test_exit_zero_without_extractors_is_still_rejected(self):
        result = subprocess.CompletedProcess([], 0, ' \n', '')
        with patch('build_gallery_tool.subprocess.run', return_value=result):
            with self.assertRaisesRegex(RuntimeError, 'No extractor output'):
                verify_tool('gallery-dl')

    def test_extractor_output_with_nonzero_exit_is_still_rejected(self):
        result = subprocess.CompletedProcess([], 2, 'instagram\n', '')
        with patch('build_gallery_tool.subprocess.run', return_value=result):
            with self.assertRaisesRegex(RuntimeError, 'exit code 2.*\ninstagram'):
                verify_tool('gallery-dl')

    def test_success_requires_the_isolated_cli_to_return_extractors(self):
        result = subprocess.CompletedProcess([], 0, 'instagram\n', '')
        with patch('build_gallery_tool.subprocess.run', return_value=result) as run:
            verify_tool('gallery-dl')
        self.assertEqual(run.call_args.args[0], ['gallery-dl', '--config-ignore', '--list-modules'])
        self.assertEqual(run.call_args.kwargs['timeout'], 60)


if __name__ == '__main__':
    unittest.main()
