# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

from pathlib import Path
import plistlib
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from artifact_audit import inspect_app, constant_version


class ArtifactInspectionSafetyTests(unittest.TestCase):
    def test_version_inspection_never_executes_the_module_or_returns_arbitrary_text(self):
        with tempfile.TemporaryDirectory() as temporary:
            marker = Path(temporary) / 'must-not-exist'
            code = compile('__version__="1.2.3"\nopen(' + repr(str(marker)) + ',"w")\n', '<fixture>', 'exec')
            self.assertEqual(constant_version(code, '__version__'), '1.2.3')
            self.assertFalse(marker.exists())
        self.assertEqual(constant_version(compile('version=(1,48,1)', '<fixture>', 'exec'), 'version'), '1.48.1')
        self.assertIsNone(constant_version(compile('__version__="not-a-version"', '<fixture>', 'exec'), '__version__'))

    def test_bundle_metadata_cannot_redirect_inspection_to_an_outside_executable(self):
        with tempfile.TemporaryDirectory() as temporary:
            app = Path(temporary)
            (app / 'Contents').mkdir()
            (app / 'Contents/Info.plist').write_bytes(plistlib.dumps(dict(CFBundleExecutable='../outside')))
            with patch('artifact_audit.subprocess.run') as run, self.assertRaises(ValueError):
                inspect_app(app)
            run.assert_not_called()

    def test_untrusted_engine_is_hashed_but_never_executed_by_default(self):
        with tempfile.TemporaryDirectory() as temporary:
            app = Path(temporary)
            main = app / 'Contents/MacOS/Main'; main.parent.mkdir(parents=True); main.write_bytes(b'fixture')
            engine = app / 'Contents/Frameworks/bin/ffmpeg'; engine.parent.mkdir(parents=True); engine.write_bytes(b'not executable')
            (app / 'Contents/Info.plist').write_bytes(plistlib.dumps(dict(CFBundleExecutable='Main')))
            with patch('PyInstaller.archive.readers.CArchiveReader', side_effect=ValueError('not an archive')), \
                    patch('artifact_audit.ffmpeg_evidence') as probe, \
                    patch('artifact_audit.subprocess.run', return_value=subprocess.CompletedProcess([], 0, '', '')):
                report = inspect_app(app)
            probe.assert_not_called()
            self.assertFalse(report['engine_probes_requested'])
            self.assertIn('NOT EXECUTED', report['ffmpeg'][0]['status'])
