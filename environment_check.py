# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Tell the one-click launchers whether this Python already has the current requirements.

Exit 0 when the recorded fingerprint matches this interpreter and requirements.txt,
otherwise 1 so the launcher installs them. --record saves the fingerprint after a
successful install. The file is local and ignored by Git.
"""
import hashlib
from pathlib import Path
import sys

PROJECT = Path(__file__).resolve().parent
STAMP = PROJECT / '.nuvel-requirements'


def fingerprint():
    # A different Python (a rebuilt venv, a new Windows install) needs its own install.
    return hashlib.sha256(sys.executable.encode('utf-8') + b'\0' +
                          (PROJECT / 'requirements.txt').read_bytes()).hexdigest()


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv == ['--record']:
        STAMP.write_text(fingerprint() + '\n', encoding='ascii')
        return 0
    if argv:
        print('Usage: environment_check.py [--record]', file=sys.stderr)
        return 2
    try:
        return 0 if STAMP.read_text(encoding='ascii').strip() == fingerprint() else 1
    except FileNotFoundError:
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
