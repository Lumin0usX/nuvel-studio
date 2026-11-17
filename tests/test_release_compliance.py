# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import release_tools


class ReleaseComplianceTests(unittest.TestCase):
    def test_gallery_hold_blocks_old_archive_collection_and_all_remote_commands(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with patch('build_gallery_tool.verify_licenses', side_effect=RuntimeError('license hold')), \
                    patch('release_tools.subprocess.run') as run, \
                    patch('release_tools.manifest') as manifest:
                with self.assertRaisesRegex(RuntimeError, 'license hold'):
                    release_tools.collect(root, 'macos-arm64', root / 'release')
                with self.assertRaisesRegex(RuntimeError, 'license hold'):
                    release_tools.publish(root / 'release', 'v2.0.0')
                run.assert_not_called()
                manifest.assert_not_called()
                self.assertFalse((root / 'release').exists())


if __name__ == '__main__':
    unittest.main()
