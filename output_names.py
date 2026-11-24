# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Literal output names and naming presets shared by the media and image downloaders."""
import ctypes
import os
from pathlib import Path
import re
import secrets
import string
import sys
import time
import unicodedata


INVALID_NAME = 'Use a file name without folders or these characters: < > : " / \\ | ? *'
LONG_NAME = 'The file name is too long. Choose a shorter name.'
MEDIA_EXTENSIONS = frozenset(('mp4', 'mkv', 'webm', 'mov', 'avi', 'm4v', 'flv', 'ts',
                              'mp3', 'm4a', 'aac', 'opus', 'ogg', 'wav', 'flac', 'aiff',
                              'jpg', 'jpeg', 'png', 'webp', 'gif', 'avif', 'heic', 'heif',
                              'tif', 'tiff', 'bmp', 'jxl', 'ico'))


def validate_output_name(value=''):
    if not isinstance(value, str):
        raise ValueError(INVALID_NAME)
    name = unicodedata.normalize('NFC', value.strip())
    if not name:
        return ''
    if re.search(r'[<>:"/\\|?*\x00-\x1f\x7f]', name) or name in ('.', '..') or name.endswith('.'):
        raise ValueError(INVALID_NAME)
    # The engine selects the real extension from the format, never from this field.
    while Path(name).suffix.lower().lstrip('.') in MEDIA_EXTENSIONS:
        name = name[:-len(Path(name).suffix)].rstrip()
    if not name or name.endswith('.') or re.fullmatch(r'(?i)(con|prn|aux|nul|com[0-9¹²³]|lpt[0-9¹²³])', name.split('.')[0].rstrip()):
        raise ValueError(INVALID_NAME)
    if len(name.encode('utf-8')) > 160:
        raise ValueError(LONG_NAME)
    return name


# 'custom' uses the literal name typed by the person; every other preset is
# generated, and save_named_file() keeps each result unique in the folder.
NAME_PRESETS = ('source', 'title', 'title_date', 'platform_date', 'date_time', 'random', 'custom')
RANDOM_ALPHABET = string.ascii_letters + string.digits
INVALID_PRESET = 'Choose a naming preset from the list.'
FILE_HIDDEN = 0x2  # FILE_ATTRIBUTE_HIDDEN


def validate_name_preset(value='source'):
    if value not in NAME_PRESETS:
        raise ValueError(INVALID_PRESET)
    return value


def preset_stem(preset, title, platform, moment, source):
    """Fill a generated preset. title/source are fields chosen by the caller:
    yt-dlp template fields for media, literal file stems for images."""
    date, clock = time.strftime('%Y-%m-%d', moment), time.strftime('%H-%M-%S', moment)
    return dict(source=source, title=title, title_date=f'{title} {date}',
                platform_date=f'{platform} {date} {clock}', date_time=f'{date} {clock}')[preset]


def random_stem():
    """An HWID-style name such as aZ3k-Q9xT-2bLm-7Rp0, drawn per file.

    Case-insensitive filesystems can still treat two IDs as equal, so
    save_named_file()'s exclusive creation remains the uniqueness guarantee."""
    return '-'.join(''.join(secrets.choice(RANDOM_ALPHABET) for _ in range(4)) for _ in range(4))


def hide_staging(path):
    """Dot-prefixed staging folders are hidden by Finder, not by Windows Explorer."""
    if sys.platform == 'win32' and not ctypes.windll.kernel32.SetFileAttributesW(str(path), FILE_HIDDEN):
        raise ctypes.WinError()


def save_named_file(source, folder, stem, check_cancel=lambda: None):
    """Publish a completed file with exclusive creation, preserving any namesakes."""
    source, folder = Path(source), Path(folder)
    for number in range(10000):
        check_cancel()
        suffix = (f' ({number})' if number else '') + source.suffix
        # Source-generated names can already fill the filesystem's component
        # limit. Leave room for the collision suffix without splitting Unicode.
        prefix = stem.encode('utf-8')[:255 - len(suffix.encode('utf-8'))].decode('utf-8', errors='ignore')
        name = prefix + suffix
        target = folder / name
        # Staging lives inside the destination, so a hard link publishes large
        # videos without a second copy. Linking never replaces an existing file.
        try:
            os.link(source, target)
            return target
        except FileExistsError:
            continue
        except OSError:
            pass  # FAT/exFAT and some network shares have no hard links: copy instead.
        try:
            destination = target.open('xb')
        except FileExistsError:
            continue
        try:
            with destination, source.open('rb') as stream:
                while block := stream.read(1024 * 1024):
                    check_cancel()
                    destination.write(block)
        except BaseException:
            target.unlink(missing_ok=True)
            raise
        return target
    raise RuntimeError('Too many files with this name. Choose another file name.')
