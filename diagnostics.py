# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Redact common authentication material before engine diagnostics leave memory.

This is defense in depth, not a guarantee for arbitrary upstream error formats.
Never enable upstream debug/header dumps or request full cookie jars in reports.
"""
import logging
import re
from urllib.parse import urlsplit, urlunsplit


def safe_diagnostic(value):
    text = str(value)
    if re.search(r'invalid Netscape|does not look like a Netscape', text, re.I):
        return 'Invalid Netscape cookies file. Cookie contents omitted.'
    def url(match):
        try:
            parts = urlsplit(match[0])
            host = parts.hostname or ''
            if ':' in host:
                host = '[' + host + ']'
            if parts.port:
                host += ':' + str(parts.port)
            return urlunsplit((parts.scheme, host, parts.path, '', ''))
        except ValueError:
            return '[redacted URL]'
    text = re.sub(r'https?://[^\s<>"\x27]+', url, text)
    text = re.sub(r'(?im)\b(?:authorization|proxy-authorization|set-cookie|cookie)\s*[:=][^\r\n]*',
                  '[redacted authentication header]', text)
    text = re.sub(r'(?i)\b(?:password|access[_-]?token|refresh[_-]?token|api[_-]?key|client[_-]?secret)\s*[=:]\s*[^\s,;]+',
                  '[redacted credential]', text)
    text = re.sub(r'\b(?:gh[pousr]_[A-Za-z0-9]{20,255}|github_pat_[A-Za-z0-9_]{30,255})\b', '[redacted token]', text)
    text = re.sub(r'\beyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\b', '[redacted token]', text)
    text = re.sub(r'(?m)^(?:#HttpOnly_)?\.?[A-Za-z0-9.-]+(?:\t|\\t)(?:TRUE|FALSE)(?:\t|\\t)[^\r\n]*',
                  '[redacted cookie record]', text)
    return text[:4000]


class SafeLogger:
    def debug(self, message, *args, **kwargs):
        pass  # Engine debug can contain raw response headers and account data.

    def info(self, message, *args, **kwargs):
        pass

    def warning(self, message, *args, **kwargs):
        logging.getLogger('nuvel.engines').warning(safe_diagnostic(message))

    def error(self, message, *args, **kwargs):
        logging.getLogger('nuvel.engines').error(safe_diagnostic(message))
