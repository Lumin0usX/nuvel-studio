# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import environment_check


class EnvironmentCheckTests(unittest.TestCase):
    def test_launchers_reinstall_only_after_requirements_or_python_change(self):
        with tempfile.TemporaryDirectory() as folder:
            project = Path(folder)
            (project / 'requirements.txt').write_text('yt-dlp>=1\n', encoding='utf-8')
            with patch.object(environment_check, 'PROJECT', project), \
                    patch.object(environment_check, 'STAMP', project / '.nuvel-requirements'):
                self.assertEqual(environment_check.main([]), 1)
                self.assertEqual(environment_check.main(['--record']), 0)
                self.assertEqual(environment_check.main([]), 0)
                (project / 'requirements.txt').write_text('yt-dlp>=2\n', encoding='utf-8')
                self.assertEqual(environment_check.main([]), 1)
                environment_check.main(['--record'])
                with patch.object(environment_check.sys, 'executable', str(project / 'other-python')):
                    self.assertEqual(environment_check.main([]), 1)
                self.assertEqual(environment_check.main(['--unknown']), 2)


if __name__ == '__main__':
    unittest.main()
