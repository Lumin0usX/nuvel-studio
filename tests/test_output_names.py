# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

import base64
import io
from pathlib import Path
import subprocess
import tempfile
import threading
import unittest
from unittest.mock import Mock, patch

from glass_app import StudioAPI
import image_download as images
from output_names import (validate_output_name, validate_name_preset, preset_stem, random_stem, hide_staging,
                          save_named_file, NAME_PRESETS)
import re
from download_engine import platform_label
import os
import sys
import time


class OutputNameTests(unittest.TestCase):
    def test_blank_unicode_names_extensions_and_literal_templates(self):
        for raw, expected in [('', ''), ('  ', ''), (' ทริป 京都 2026.mp4 ', 'ทริป 京都 2026'),
                              ('100% %(title)s {id}.PNG', '100% %(title)s {id}'),
                              ('part.2026', 'part.2026'), ('NU\u0308VEL', 'NÜVEL'), ('Trip.mp4.png', 'Trip')]:
            with self.subTest(raw=raw):
                self.assertEqual(validate_output_name(raw), expected)
                self.assertEqual(validate_output_name(expected), expected)

    def test_paths_reserved_names_controls_and_long_names_are_rejected(self):
        for name in ('../clip', '/tmp/clip', 'C:\\clip', 'clip?', '.', '..', 'CON', 'nul.txt',
                     'LPT1', 'COM¹', 'clip.', 'a\nb', 'a\x00b', 'ก' * 54, 123, None):
            with self.subTest(name=name), self.assertRaises(ValueError):
                validate_output_name(name)

    def test_collision_and_failed_copy_preserve_existing_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'source.mp3'; source.write_bytes(b'new audio')
            existing = root / 'Trip.mp3'; existing.write_bytes(b'old audio')
            target = save_named_file(source, root, 'Trip')
            self.assertEqual(target.name, 'Trip (1).mp3')
            self.assertEqual(target.read_bytes(), b'new audio')
            self.assertEqual(existing.read_bytes(), b'old audio')
            cancel = Mock(side_effect=[None, RuntimeError('cancelled')])
            # Copying is the fallback on filesystems without hard links.
            with self.assertRaisesRegex(RuntimeError, 'cancelled'), patch('output_names.os.link', side_effect=OSError('no links')):
                save_named_file(source, root, 'Cancelled', cancel)
            self.assertFalse((root / 'Cancelled.mp3').exists())
            self.assertEqual(source.read_bytes(), b'new audio')

    def test_long_source_name_collision_keeps_extension_and_valid_unicode(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            source = root / 'source.png'; source.write_bytes(b'new')
            stem = 'ก' * 83
            existing = root / (stem + '.png'); existing.write_bytes(b'keep')
            target = save_named_file(source, root, stem)
            self.assertLessEqual(len(target.name.encode('utf-8')), 255)
            self.assertTrue(target.name.endswith(' (1).png'))
            self.assertEqual(target.read_bytes(), b'new')
            self.assertEqual(existing.read_bytes(), b'keep')

    def test_hard_link_publishes_without_copy_and_never_replaces_namesakes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'staged.mp4'; source.write_bytes(b'video')
            existing = root / 'Clip.mp4'; existing.write_bytes(b'keep')
            target = save_named_file(source, root, 'Clip')
            self.assertEqual(target.name, 'Clip (1).mp4')
            self.assertTrue(os.path.samefile(source, target))
            self.assertEqual(existing.read_bytes(), b'keep')


class NamePresetTests(unittest.TestCase):
    MOMENT = time.struct_time((2026, 11, 24, 18, 30, 5, 1, 328, -1))

    def test_presets_are_validated_and_filled_from_caller_fields(self):
        self.assertEqual(validate_name_preset(), 'source')
        for preset in NAME_PRESETS:
            self.assertEqual(validate_name_preset(preset), preset)
        for preset in ('', 'Title', None, 1, '../x'):
            with self.subTest(preset=preset), self.assertRaises(ValueError):
                validate_name_preset(preset)
        filled = {preset: preset_stem(preset, 'ทริป', 'YouTube', self.MOMENT, 'ทริป [Youtube-1]')
                  for preset in NAME_PRESETS if preset not in ('custom', 'random')}
        self.assertEqual(filled, dict(source='ทริป [Youtube-1]', title='ทริป', title_date='ทริป 2026-11-24',
                                      platform_date='YouTube 2026-11-24 18-30-05', date_time='2026-11-24 18-30-05'))
        for stem in filled.values():
            self.assertEqual(validate_output_name(stem), stem)

    def test_random_ids_are_hwid_style_and_distinct(self):
        ids = [random_stem() for _ in range(2000)]
        for value in ids:
            self.assertRegex(value, r'^[A-Za-z0-9]{4}(-[A-Za-z0-9]{4}){3}$')
            self.assertEqual(validate_output_name(value), value)
        self.assertEqual(len(set(ids)), len(ids))
        characters = ''.join(ids)
        for pattern in ('[a-z]', '[A-Z]', '[0-9]'):
            self.assertRegex(characters, pattern)

    def test_platform_labels_are_path_safe_names(self):
        for url, label in [('https://www.youtube.com/watch?v=1', 'YouTube'), ('https://youtu.be/1', 'YouTube'),
                           ('https://x.com/a/status/1', 'X'), ('https://xhslink.com/a', 'Xiaohongshu'),
                           ('https://m.facebook.com/v', 'Facebook'), ('https://media.example.org/a.jpg', 'media.example.org'),
                           ('file:///tmp/clip.mp4', 'NUVEL')]:
            with self.subTest(url=url):
                self.assertEqual(platform_label(url), label)
                self.assertEqual(validate_output_name(label), label)

    def test_staging_is_hidden_in_windows_explorer(self):
        with tempfile.TemporaryDirectory() as folder:
            if sys.platform == 'win32':
                import stat
                hide_staging(folder)
                self.assertTrue(os.stat(folder).st_file_attributes & stat.FILE_ATTRIBUTE_HIDDEN)
                return
            hide_staging(folder)  # Finder already hides dot-prefixed folders.
            with patch('output_names.sys.platform', 'win32'), patch('output_names.ctypes') as native:
                native.windll.kernel32.SetFileAttributesW.return_value = 1
                hide_staging(folder)
                native.windll.kernel32.SetFileAttributesW.assert_called_once_with(folder, 0x2)
                native.windll.kernel32.SetFileAttributesW.return_value = 0
                native.WinError.return_value = OSError('denied')
                with self.assertRaisesRegex(OSError, 'denied'):
                    hide_staging(folder)


class NamedDownloadTests(unittest.TestCase):
    def setUp(self):
        with patch.object(StudioAPI, '_scan'):
            self.api = StudioAPI()

    def test_api_passes_optional_name_for_every_mode_and_rejects_invalid_names_before_start(self):
        with tempfile.TemporaryDirectory() as folder:
            for mode in ('video', 'audio', 'image'):
                self.api._update(phase='idle')
                with patch('glass_app.threading.Thread') as worker:
                    result = self.api.start_download(dict(url='https://example.org/clip', folder=folder,
                                                         mode=mode, output_name=' ชื่อใหม่.mp4 '))
                    self.assertEqual(result, {'ok': True})
                    self.assertEqual(worker.call_args.kwargs['kwargs']['output_name'], 'ชื่อใหม่')
            self.api._update(phase='idle')
            with patch('glass_app.threading.Thread') as worker:
                result = self.api.start_download(dict(url='https://example.org/clip', folder=folder, output_name='../bad'))
                self.assertIn('error', result)
                worker.assert_not_called()
                self.assertEqual(self.api.snapshot()['phase'], 'idle')

    def test_api_normalizes_presets_for_every_mode(self):
        with tempfile.TemporaryDirectory() as folder:
            cases = [(dict(name_preset='date_time', output_name='ignored'), ('', 'date_time')),
                     (dict(name_preset='random', output_name='ignored'), ('', 'random')),
                     (dict(name_preset='custom', output_name=' ทริป '), ('ทริป', 'custom')),
                     (dict(name_preset='custom', output_name=' '), ('', 'source')),
                     (dict(output_name='Legacy client'), ('Legacy client', 'custom')),
                     (dict(), ('', 'source'))]
            for mode in ('video', 'audio', 'image'):
                for request, expected in cases:
                    with self.subTest(mode=mode, request=request), patch('glass_app.threading.Thread') as worker:
                        self.api._update(phase='idle')
                        result = self.api.start_download(dict(url='https://example.org/clip', folder=folder, mode=mode, **request))
                        self.assertEqual(result, {'ok': True})
                        kwargs = worker.call_args.kwargs['kwargs']
                        self.assertEqual((kwargs['output_name'], kwargs['name_preset']), expected)
            self.api._update(phase='idle')
            with patch('glass_app.threading.Thread') as worker:
                result = self.api.start_download(dict(url='https://example.org/clip', folder=folder, name_preset='%(title)s'))
                self.assertEqual(result, {'error': 'Choose a naming preset from the list.'})
                worker.assert_not_called()

    def test_real_presets_publish_unique_files_and_leave_no_folders(self):
        import yt_dlp
        from platform_runtime import ffmpeg_path
        original = yt_dlp.YoutubeDL
        def downloader(opts):
            return original(dict(opts, enable_file_urls=True))
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'source.mp4'
            output = root / 'output'; output.mkdir()
            subprocess.run([ffmpeg_path(), '-hide_banner', '-loglevel', 'error', '-f', 'lavfi',
                            '-i', 'color=s=64x48:r=10', '-f', 'lavfi', '-i', 'sine=frequency=440',
                            '-t', '0.3', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', str(source)],
                           check=True, capture_output=True, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
            moment = time.struct_time((2026, 11, 24, 18, 30, 5, 1, 328, -1))
            with patch('yt_dlp.YoutubeDL', side_effect=downloader), patch('glass_app.time.localtime', return_value=moment):
                expected = []
                for preset, mode, quality, name in [('title', 'video', 'best', 'source.mp4'), ('title', 'video', 'best', 'source (1).mp4'),
                                                    ('title_date', 'audio', '128', 'source 2026-11-24.mp3'),
                                                    ('platform_date', 'video', 'best', 'NUVEL 2026-11-24 18-30-05.mp4'),
                                                    ('date_time', 'audio', '128', '2026-11-24 18-30-05.mp3'),
                                                    ('date_time', 'audio', '128', '2026-11-24 18-30-05 (1).mp3'),
                                                    ('source', 'video', 'best', 'source [Generic-source].mp4'),
                                                    ('source', 'video', 'best', 'source [Generic-source] (1).mp4')]:
                    self.api._download(source.as_uri(), str(output), mode, 'none', '', quality, name_preset=preset)
                    state = self.api.snapshot()
                    self.assertEqual(state['phase'], 'done', state['error'])
                    self.assertEqual(state['history'][0]['title'], name)
                    expected.append(name)
                for _ in range(2):
                    self.api._download(source.as_uri(), str(output), 'audio', 'none', '', '128', name_preset='random')
                    state = self.api.snapshot()
                    self.assertEqual(state['phase'], 'done', state['error'])
                    self.assertRegex(state['history'][0]['title'], r'^[A-Za-z0-9]{4}(-[A-Za-z0-9]{4}){3}\.mp3$')
            randoms = [path.name for path in output.iterdir() if path.name not in expected]
            self.assertEqual(len(randoms), 2)
            self.assertNotEqual(randoms[0], randoms[1])
            self.assertTrue(all(path.is_file() and path.stat().st_size for path in output.iterdir()))
            self.assertFalse([path for path in output.iterdir() if path.is_dir()])

    def test_media_uses_literal_name_after_conversion_and_preserves_same_named_video(self):
        import yt_dlp
        original = yt_dlp.YoutubeDL
        with tempfile.TemporaryDirectory() as folder:
            video = Path(folder) / '100% %(title)s.mp4'; video.write_bytes(b'keep this video')
            def create_downloader(opts):
                # Exercise yt-dlp's real template parser, then emulate completed conversion.
                with original(dict(quiet=True)) as parser:
                    filename = parser.prepare_filename(dict(title='SOURCE', id='1', ext='mp3'), outtmpl=opts['outtmpl'])
                self.assertEqual(Path(filename).suffix, '.mp3')
                self.assertNotIn('100%', Path(filename).name)
                self.assertNotEqual(Path(filename).parent, Path(folder))
                # Real yt-dlp creates the per-result folder in the staging workspace.
                Path(filename).parent.mkdir(parents=True, exist_ok=True)
                Path(filename).write_bytes(b'converted audio')
                def download(_):
                    opts['post_hooks'][0](filename)
                    return 0
                engine = Mock(); engine.__enter__ = Mock(return_value=engine); engine.__exit__ = Mock(return_value=False)
                engine.download.side_effect = download
                return engine
            with patch('yt_dlp.YoutubeDL', side_effect=create_downloader), patch('glass_app.ffmpeg_path', return_value='ffmpeg'):
                for _ in range(2):
                    self.api._download('https://example.org/clip', folder, 'audio', 'none', '', '128', '100% %(title)s')
                    self.assertEqual(self.api.snapshot()['phase'], 'done')
            self.assertEqual(video.read_bytes(), b'keep this video')
            self.assertEqual((Path(folder) / '100% %(title)s.mp3').read_bytes(), b'converted audio')
            self.assertEqual((Path(folder) / '100% %(title)s (1).mp3').read_bytes(), b'converted audio')
            self.assertFalse(list(Path(folder).glob('.studio-download-*')))
            self.assertEqual(self.api.snapshot()['history'][0]['title'], '100% %(title)s (1).mp3')

    def test_multiple_video_results_use_distinct_intermediates_and_numbered_output_names(self):
        import yt_dlp
        original = yt_dlp.YoutubeDL
        def downloader(opts):
            def download(_):
                with original(dict(quiet=True)) as parser:
                    paths = []
                    for index in range(2):
                        filename = parser.prepare_filename(dict(title='Source', id=str(index), ext='mp4'), outtmpl=opts['outtmpl'])
                        paths.append(filename)
                        Path(filename).parent.mkdir(parents=True, exist_ok=True)
                        Path(filename).write_bytes(f'video {index}'.encode())
                        opts['post_hooks'][0](filename)
                    self.assertNotEqual(paths[0], paths[1])
                return 0
            engine = Mock(); engine.__enter__ = Mock(return_value=engine); engine.__exit__ = Mock(return_value=False)
            engine.download.side_effect = download
            return engine
        with tempfile.TemporaryDirectory() as folder, patch('yt_dlp.YoutubeDL', side_effect=downloader), \
                patch('glass_app.ffmpeg_path', return_value='ffmpeg'), patch('glass_app.add_video_postprocessor'):
            self.api._download('https://example.org/post', folder, 'video', 'none', '', 'best', 'Trip')
            self.assertEqual(self.api.snapshot()['phase'], 'done', self.api.snapshot()['error'])
            self.assertEqual((Path(folder) / 'Trip.mp4').read_bytes(), b'video 0')
            self.assertEqual((Path(folder) / 'Trip (1).mp4').read_bytes(), b'video 1')

    def test_direct_image_uses_custom_name_actual_extension_and_collision_suffix(self):
        data = base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl6nT8AAAAASUVORK5CYII=')
        with tempfile.TemporaryDirectory() as folder:
            existing = Path(folder) / 'ทริป.png'; existing.write_bytes(b'keep')
            response = io.BytesIO(data); response.headers = {}
            with patch.object(images, 'urlopen', return_value=response):
                result = images.download_images('https://example.org/photo.jpg', folder, threading.Event(), Mock(), output_name='ทริป.jpg')
            self.assertEqual(result['title'], 'ทริป (1).png')
            self.assertEqual((Path(folder) / result['title']).read_bytes(), data)
            self.assertEqual(existing.read_bytes(), b'keep')

    def test_real_named_video_and_audio_conversion_preserve_previous_outputs(self):
        import yt_dlp
        from platform_runtime import ffmpeg_path
        original = yt_dlp.YoutubeDL
        # Permit only this test's controlled local fixture, without a network server.
        def downloader(opts):
            return original(dict(opts, enable_file_urls=True))
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'source.mp4'
            output = root / 'output'; output.mkdir()
            subprocess.run([ffmpeg_path(), '-hide_banner', '-loglevel', 'error', '-f', 'lavfi',
                            '-i', 'color=s=64x48:r=10', '-f', 'lavfi', '-i', 'sine=frequency=440',
                            '-t', '0.3', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', str(source)],
                           check=True, capture_output=True, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
            with patch('yt_dlp.YoutubeDL', side_effect=downloader):
                for mode, quality, suffix in [('video', 'best', '.mp4'), ('audio', '128', '.mp3'), ('audio', 'best', '.m4a')]:
                    self.api._download(source.as_uri(), str(output), mode, 'none', '', quality, 'ทริป 100%')
                    state = self.api.snapshot()
                    self.assertEqual(state['phase'], 'done', state['error'])
                    self.assertEqual(state['history'][0]['title'], 'ทริป 100%' + suffix)
                    path = output / ('ทริป 100%' + suffix)
                    self.assertGreater(path.stat().st_size, 0)
                    if mode == 'video':
                        video_bytes = path.read_bytes()
                    else:
                        self.assertEqual((output / 'ทริป 100%.mp4').read_bytes(), video_bytes)
            self.assertFalse(list(output.glob('.studio-download-*')))

    def test_gallery_renames_images_in_download_order_and_preserves_formats(self):
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / 'gallery.py'
            script.write_text('import sys\nfrom pathlib import Path\np=Path(sys.argv[sys.argv.index("-D")+1])\n'
                              'for name in ["z.jpg", "a.png"]:\n f=p/name\n f.write_bytes(name.encode())\n'
                              ' print("STUDIO_IMAGE_SAVED:"+str(f),flush=True)\n', encoding='utf-8')
            import sys
            with patch.object(images, 'gallery_command', return_value=[sys.executable, str(script)]):
                result = images.download_images('https://instagram.com/p/example', folder, threading.Event(), Mock(), output_name='ทริป {id}')
            album = Path(result['folder'])
            self.assertEqual(album, Path(folder))
            self.assertEqual(result['count'], 2)
            self.assertEqual(result['title'], 'ทริป {id}')
            self.assertEqual((album / 'ทริป {id}-001.jpg').read_bytes(), b'z.jpg')
            self.assertEqual((album / 'ทริป {id}-002.png').read_bytes(), b'a.png')
            self.assertFalse([p for p in album.iterdir() if p.is_dir()])

    def test_gallery_and_direct_images_use_generated_presets(self):
        moment = time.struct_time((2026, 11, 24, 18, 30, 5, 1, 328, -1))
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / 'gallery.py'
            script.write_text('import sys\nfrom pathlib import Path\np=Path(sys.argv[sys.argv.index("-D")+1])\n'
                              'for name in ["z.jpg", "a.png"]:\n f=p/name\n f.write_bytes(name.encode())\n'
                              ' print("STUDIO_IMAGE_SAVED:"+str(f),flush=True)\n', encoding='utf-8')
            output = Path(folder) / 'output'; output.mkdir()
            data = base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl6nT8AAAAASUVORK5CYII=')
            import sys as runtime
            with patch.object(images, 'gallery_command', return_value=[runtime.executable, str(script)]), \
                    patch('image_download.time.localtime', return_value=moment):
                album = images.download_images('https://www.instagram.com/p/example', str(output), threading.Event(), Mock(),
                                               name_preset='platform_date')
                title = images.download_images('https://instagram.com/p/example', str(output), threading.Event(), Mock(),
                                               name_preset='title_date')
                response = io.BytesIO(data); response.headers = {}
                with patch.object(images, 'urlopen', return_value=response):
                    direct = images.download_images('https://example.org/photo.jpg', str(output), threading.Event(), Mock(),
                                                    name_preset='date_time')
            self.assertEqual(album['title'], 'ภาพจาก www.instagram.com (2 ภาพ)')
            self.assertEqual(direct['title'], '2026-11-24 18-30-05.png')
            self.assertEqual(sorted(p.name for p in output.iterdir()), [
                '2026-11-24 18-30-05.png', 'Instagram 2026-11-24 18-30-05-001.jpg', 'Instagram 2026-11-24 18-30-05-002.png',
                'a 2026-11-24-002.png', 'z 2026-11-24-001.jpg'])
            self.assertTrue(all(p.is_file() for p in output.iterdir()))
            before = set(output.iterdir())
            with patch.object(images, 'gallery_command', return_value=[runtime.executable, str(script)]):
                images.download_images('https://instagram.com/p/example', str(output), threading.Event(), Mock(), name_preset='random')
            randoms = sorted(p.name for p in set(output.iterdir()) - before)
            self.assertEqual(len(randoms), 2)
            self.assertEqual(sorted(Path(name).suffix for name in randoms), ['.jpg', '.png'])
            for name in randoms:
                self.assertRegex(Path(name).stem, r'^[A-Za-z0-9]{4}(-[A-Za-z0-9]{4}){3}$')
            with self.assertRaisesRegex(ValueError, 'naming preset'):
                images.download_images('https://example.org/photo.jpg', str(output), threading.Event(), Mock(), name_preset='bad')

