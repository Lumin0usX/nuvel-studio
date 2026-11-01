# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Use the packaged CA bundle instead of relying on a build-machine OpenSSL path."""
import os
import ssl

import certifi


def verified_context():
    # Explicit administrator/user trust overrides remain supported. Invalid
    # overrides fail closed; never fall back to an unverified connection.
    return ssl.create_default_context(
        cafile=os.environ.get('SSL_CERT_FILE') or certifi.where(),
        capath=os.environ.get('SSL_CERT_DIR') or None,
    )
