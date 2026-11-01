# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

import ssl
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from urllib.request import HTTPSHandler

from secure_http import verified_context
from release_client import ReleaseClient


class PortableTLSVerificationTests(unittest.TestCase):
    def test_packaged_roots_load_with_hostname_and_certificate_verification_required(self):
        with patch.dict('os.environ', {'SSL_CERT_FILE': '', 'SSL_CERT_DIR': ''}):
            context = verified_context()
            client = ReleaseClient('')
        self.assertEqual(context.verify_mode, ssl.CERT_REQUIRED)
        self.assertTrue(context.check_hostname)
        self.assertGreater(len(context.get_ca_certs()), 0)
        handler = next(h for h in client.opener.handlers if isinstance(h, HTTPSHandler))
        self.assertIsNotNone(handler._context)
        self.assertTrue(handler._context.check_hostname)
        self.assertEqual(handler._context.verify_mode, ssl.CERT_REQUIRED)

    def test_missing_explicit_trust_override_fails_instead_of_disabling_verification(self):
        with tempfile.TemporaryDirectory() as directory, \
                patch.dict('os.environ', {'SSL_CERT_FILE': str(Path(directory) / 'missing.pem'), 'SSL_CERT_DIR': ''}):
            with self.assertRaises(FileNotFoundError):
                verified_context()
