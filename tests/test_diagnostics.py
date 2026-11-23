# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

import io
import logging
import unittest

from diagnostics import safe_diagnostic, SafeLogger
from download_engine import download_error


class DiagnosticPrivacyTests(unittest.TestCase):
    def test_engine_error_hides_headers_signed_queries_and_userinfo(self):
        token = 'ghp_' + 'X' * 36
        credentials = 'person' + ':' + 'password' + '@'
        error = ('Failed https://' + credentials + 'example.invalid/video?signature=secret#fragment\n'
                 'Cookie: session=private-cookie\nAuthorization: Bearer ' + token)
        result = download_error(RuntimeError(error))
        for secret in ('person:', 'password@', 'signature=', 'private-cookie', token, '#fragment'):
            self.assertNotIn(secret, result)
        self.assertIn('example.invalid/video', result)

    def test_login_wall_that_suggests_cookies_gets_login_hint(self):
        error = ('ERROR: [Instagram] C6q: Instagram sent an empty media response. Check if this post is '
                 'accessible in your browser without being logged-in. If it is not, then use '
                 '--cookies-from-browser or --cookies for the authentication.')
        self.assertTrue(download_error(RuntimeError(error)).startswith('คลิปอาจต้องล็อกอิน'))

    def test_unreadable_safari_cookies_get_access_hint(self):
        for error in ("[Errno 1] Operation not permitted: '/x/Cookies.binarycookies'",
                      "Unable to find chrome cookies database in '/x'"):
            self.assertIn('Full Disk Access', download_error(RuntimeError(error)))

    def test_cookie_parse_errors_and_records_are_not_returned_verbatim(self):
        for message in ('invalid Netscape format: private-cookie-value',
                        '.example.invalid\tTRUE\t/\tTRUE\t9999999999\tsession\tprivate-cookie-value',
                        'API_KEY=private-cookie-value'):
            self.assertNotIn('private-cookie-value', safe_diagnostic(message))

    def test_logger_does_not_emit_debug_and_redacts_warning(self):
        stream = io.StringIO(); handler = logging.StreamHandler(stream)
        logger = logging.getLogger('nuvel.engines'); logger.addHandler(handler)
        self.addCleanup(logger.removeHandler, handler)
        safe = SafeLogger()
        safe.debug('raw private-cookie-value')
        safe.warning('Cookie: private-cookie-value')
        self.assertNotIn('private-cookie-value', stream.getvalue())
        self.assertIn('redacted', stream.getvalue())
