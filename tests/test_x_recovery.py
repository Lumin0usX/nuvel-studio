# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

import json
import threading
import unittest
from unittest.mock import patch

import x_recovery
from download_engine import download_error

TWEET = '1087791357756956680'
VIDEO = 'https://video.twimg.com/ext_tw_video/1087791272830607360/pu/vid/{}/clip{}.mp4?tag=6'
METADATA = json.dumps(dict(text='Launch day https://t.co/abc', user=dict(screen_name='Example'),
                           mediaDetails=[dict(video_info=dict(variants=[
                               dict(url=VIDEO.format('640x360', 1)), dict(url=VIDEO.format('1280x720', 2)),
                               dict(url=VIDEO.format('320x180', 3))]))])).encode()
MP4 = b'\x00\x00\x00\x18ftypmp42'


class Network:
    """Fake CDX/Wayback/CDN responses keyed by URL fragments."""
    def __init__(self, live=True, archived=True):
        self.live, self.archived, self.calls = live, archived, []

    def __call__(self, url, cancel, limit=0, headers=None, attempts=3):
        self.calls.append(url)
        if url.startswith(x_recovery.CDX):
            if 'syndication' in url:
                return 200, (f'20221114073757 https://cdn.syndication.twimg.com/tweet-result?id={TWEET}\n'
                             f'20221114073757 https://cdn.syndication.twimg.com/tweet-result?id={TWEET}9\n').encode()
            return 200, (b'20220905235930 ' + url.split('url=')[1].split('&')[0].encode()) if self.archived else b''
        if 'tweet-result' in url:
            return 200, METADATA
        if url.startswith('https://video.twimg.com/'):
            return (206, MP4) if self.live else (404, b'')
        return 200, MP4


class XRecoveryTests(unittest.TestCase):
    def test_status_links_are_recognised(self):
        self.assertEqual(x_recovery.tweet_parts(f'https://x.com/Example/status/{TWEET}?s=20'), ('Example', TWEET))
        self.assertEqual(x_recovery.tweet_parts(f'https://twitter.com/i/web/status/{TWEET}'), ('', TWEET))
        self.assertEqual(x_recovery.tweet_parts(f'https://x.com/i/status/{TWEET}/video/1'), ('', TWEET))
        self.assertIsNone(x_recovery.tweet_parts('https://x.com/Example'))
        self.assertIsNone(x_recovery.tweet_parts(f'https://example.com/a/status/{TWEET}'))

    def test_best_live_copy_is_chosen_and_named(self):
        with patch.object(x_recovery, '_get', Network()):
            result = x_recovery.recover_x_video(f'https://x.com/i/status/{TWEET}', threading.Event())
        self.assertEqual(result['url'], VIDEO.format('1280x720', 2))
        self.assertEqual(result['title'], 'Launch day')
        self.assertEqual(result['stem'], f'X-Example-{TWEET} [recovered]')

    def test_quality_ceiling_and_archive_fallback(self):
        network = Network(live=False)
        with patch.object(x_recovery, '_get', network):
            result = x_recovery.recover_x_video(f'https://x.com/a/status/{TWEET}', threading.Event(), '480')
        self.assertTrue(result['url'].startswith('https://web.archive.org/web/20220905235930id_/'))
        self.assertIn('640x360', result['url'])

    def test_nothing_recoverable_returns_none(self):
        with patch.object(x_recovery, '_get', Network(live=False, archived=False)):
            self.assertIsNone(x_recovery.recover_x_video(f'https://x.com/a/status/{TWEET}', threading.Event()))
        self.assertIsNone(x_recovery.recover_x_video('https://youtube.com/watch?v=x', threading.Event()))

    def test_archive_outage_is_not_reported_as_missing(self):
        with patch.object(x_recovery, '_get', lambda *a, **k: (200, b'<html>Temporarily Offline</html>')):
            with self.assertRaisesRegex(RuntimeError, 'ไม่ตอบสนอง'):
                x_recovery.recover_x_video(f'https://x.com/a/status/{TWEET}', threading.Event())

    def test_missing_archive_gets_specific_hint(self):
        error = RuntimeError('ERROR: No video could be found in this tweet\nไม่พบสำเนาวิดีโอของโพสต์นี้ใน Web Archive')
        self.assertTrue(download_error(error).startswith('โพสต์นี้อาจถูกลบไปแล้ว'))
