# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Find public archived copies of an X/Twitter video after the post is gone.

Only public sources are used: the Internet Archive's capture of X's
embed (syndication) metadata, then the media file on X's CDN (often still
served after deletion) or the Internet Archive's own copy of that file.
No cookies are sent to any of these hosts.
"""
import json
import re
import time
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, quote, urlsplit
from urllib.request import Request, urlopen

from secure_http import verified_context

X_HOSTS = ('x.com', 'twitter.com', 'mobile.twitter.com', 'mobile.x.com', 'fxtwitter.com',
           'vxtwitter.com', 'fixupx.com')
CDX = 'https://web.archive.org/cdx/search/cdx'
WAYBACK = 'https://web.archive.org/web/{timestamp}id_/{url}'
SYNDICATION = 'cdn.syndication.twimg.com/tweet-result?id={id}'
VIDEO_URL = re.compile(r'https://video\.twimg\.com/[^"\'\s\\<>]+?\.mp4(?:\?[^"\'\s\\<>]*)?')
SIZE = re.compile(r'/(\d{2,5})x(\d{2,5})/')
USER_AGENT = 'Mozilla/5.0 NUVEL-Studio'
MAX_METADATA_BYTES = 4 * 1024 * 1024


def tweet_parts(url):
    """Return (screen_name, tweet_id) for an X/Twitter status link, else None."""
    parts = urlsplit(url)
    host = (parts.hostname or '').lower().removeprefix('www.')
    if host not in X_HOSTS:
        return None
    match = re.match(r'^/(?:i(?:/web)?|([A-Za-z0-9_]{1,15}))/status(?:es)?/(\d{5,25})(?:/|$)', parts.path)
    if not match:
        return None
    return match.group(1) or '', match.group(2)


def _get(url, cancel, limit=MAX_METADATA_BYTES, headers=None, attempts=3):
    error = None
    for attempt in range(attempts):
        if cancel.is_set():
            raise RuntimeError('Download cancelled')
        try:
            request = Request(url, headers={'User-Agent': USER_AGENT, **(headers or {})})
            with urlopen(request, timeout=30, context=verified_context()) as response:
                return response.status, response.read(limit)
        except HTTPError as exc:
            # Archive gateways return 5xx under load; 4xx means "not there".
            if exc.code < 500:
                return exc.code, b''
            error = exc
        except (URLError, TimeoutError, OSError) as exc:
            error = exc
        time.sleep(1 + attempt * 2)
    raise RuntimeError(f'Web Archive ไม่ตอบสนอง ลองใหม่ภายหลัง ({error})')


def _cdx(url, cancel, *filters, match='exact', limit=10):
    query = f'{CDX}?url={quote(url, safe="")}&matchType={match}&limit={limit}&fl=timestamp,original' + \
        ''.join(f'&filter={quote(item, safe=":")}' for item in ('statuscode:200', *filters))
    status, body = _get(query, cancel)
    if status == 429 or body.lstrip()[:1] == b'<':
        # An outage/rate-limit page is not "no captures"; never report it as missing.
        raise RuntimeError('Web Archive ไม่ตอบสนองชั่วคราว ลองใหม่ภายหลัง')
    if status != 200:
        return []
    rows = [line.split(' ', 1) for line in body.decode('utf-8', 'replace').splitlines() if ' ' in line]
    return [(timestamp, original) for timestamp, original in rows if timestamp.isdigit()]


def _height(url):
    size = SIZE.search(url)
    return int(size.group(2)) if size else 0


def archived_variants(tweet_id, cancel):
    """Return (metadata, mp4 urls best-first) from archived embed metadata."""
    captures = _cdx(SYNDICATION.format(id=tweet_id), cancel, match='prefix', limit=25)
    # Prefix matching also returns longer IDs; keep only this exact post.
    captures = [row for row in captures if parse_qs(urlsplit(row[1]).query).get('id') == [tweet_id]]
    for timestamp, original in reversed(captures):  # newest capture first
        status, body = _get(WAYBACK.format(timestamp=timestamp, url=original), cancel)
        if status != 200:
            continue
        try:
            metadata = json.loads(body)
        except ValueError:
            continue
        urls = {}
        for found in VIDEO_URL.findall(body.decode('utf-8', 'replace').replace('\\/', '/')):
            urls.setdefault(found.split('?', 1)[0], found)
        if urls:
            return metadata, sorted(urls.values(), key=_height, reverse=True)
    return None, []


def _is_mp4(status, body):
    return status in (200, 206) and body[4:8] == b'ftyp'


def playable_source(url, cancel):
    """Prefer X's CDN copy; fall back to the Internet Archive's copy."""
    if _is_mp4(*_get(url, cancel, limit=16, headers={'Range': 'bytes=0-15'}, attempts=1)):
        return url
    for timestamp, original in reversed(_cdx(url.split('?', 1)[0], cancel, 'mimetype:video/mp4', match='prefix', limit=5)):
        archived = WAYBACK.format(timestamp=timestamp, url=original)
        if _is_mp4(*_get(archived, cancel, limit=16, headers={'Range': 'bytes=0-15'})):
            return archived
    return None


def recover_x_video(url, cancel, quality='best'):
    """Return dict(url, title, stem) for a recoverable copy, or None."""
    parts = tweet_parts(url)
    if not parts:
        return None
    screen_name, tweet_id = parts
    metadata, variants = archived_variants(tweet_id, cancel)
    if not variants:
        return None
    if quality.isdigit():
        capped = [item for item in variants if _height(item) <= int(quality)]
        # Without a matching size, the smallest remaining copy is the closest.
        variants = capped or sorted(variants, key=_height)
    for candidate in variants:
        source = playable_source(candidate, cancel)
        if source:
            user = (metadata.get('user') or {}).get('screen_name') or screen_name or 'x'
            user = re.sub(r'[^A-Za-z0-9_]', '_', user)[:15]
            text = re.sub(r'\s+', ' ', str(metadata.get('text') or '')).strip()
            text = re.sub(r'\s*https://t\.co/\S+', '', text)[:80].strip()
            return dict(url=source, tweet_id=tweet_id, title=text or f'@{user} {tweet_id}',
                        stem=f'X-{user}-{tweet_id} [recovered]')
    return None
