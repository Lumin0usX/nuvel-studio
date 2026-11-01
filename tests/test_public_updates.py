# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

"""Public release discovery and real staged updates using disposable app fixtures.

Transport, native acceptance and restart are mocked; extraction, hashes,
identity checks, replacement and rollback operate on real temporary files.
"""
import hashlib
import io
import json
from pathlib import Path
import plistlib
import tempfile
import unittest
from unittest.mock import Mock, patch
import zipfile

import app_updates
from app_version import DISPLAY_NAME, REPOSITORY, VERSION
import release_client as releases
import update_installer as installer


KEYS = ('windows-x64', 'macos-arm64')


def package_fixture(key, version='99.0.0'):
    """Construct the actual updater contract, including a Unicode package root."""
    root = DISPLAY_NAME + ('.app' if key == 'macos-arm64' else '')
    marker = dict(product=DISPLAY_NAME, platform=key, version=version)
    files = {'payload.txt': version.encode()}
    if key == 'macos-arm64':
        files.update({
            'Contents/Resources/studio-build.json': json.dumps(marker).encode(),
            'Contents/Info.plist': plistlib.dumps(dict(CFBundleIdentifier=installer.APP_ID,
                                                      CFBundleExecutable=DISPLAY_NAME)),
            'Contents/MacOS/' + DISPLAY_NAME: b'native executable fixture',
        })
    else:
        files.update({installer.MARKER: json.dumps(marker).encode(),
                      DISPLAY_NAME + '.exe': b'native executable fixture'})
    data = io.BytesIO()
    with zipfile.ZipFile(data, 'w') as archive:
        for name, content in files.items():
            info = zipfile.ZipInfo(root + '/' + name)
            info.external_attr = (0o100755 if 'MacOS/' in name else 0o100644) << 16
            archive.writestr(info, content)
    return root, files, data.getvalue()


def release_fixture(key, payload, tag='v99.0.0'):
    asset = releases.ASSETS[key]
    manifest = dict(schema=1, version=tag[1:], platforms={key: dict(
        name=asset, size=len(payload), sha256=hashlib.sha256(payload).hexdigest())})
    release = dict(tag_name=tag, body='Update notes', assets=[
        dict(name=releases.MANIFEST, id=1, state='uploaded', size=100),
        dict(name=asset, id=2, state='uploaded', size=len(payload)),
    ])
    return release, manifest


class PublicDiscoveryTests(unittest.TestCase):
    def test_public_checks_ignore_expired_saved_tokens_and_locked_stores(self):
        for key in KEYS:
            with self.subTest(platform=key):
                service = app_updates.AppUpdates(); service.set(platform=key)
                service.set(session_only=True)
                service.token = 'expired_saved_token'
                with patch.object(app_updates, 'credential', side_effect=OSError('locked')) as store, \
                        patch.object(app_updates, 'ReleaseClient') as client:
                    client.return_value.latest.return_value = dict(version='99.0.0', notes='notes')
                    service._check()
                client.assert_called_once_with('')
                store.assert_not_called()
                self.assertEqual(service.snapshot()['phase'], 'available')
                self.assertFalse(service.snapshot()['authenticated'])
                self.assertFalse(service.snapshot()['session_only'])

    def test_private_access_uses_saved_authorization_only_after_public_denial(self):
        for key in KEYS:
            with self.subTest(platform=key):
                service = app_updates.AppUpdates(); service.set(platform=key)
                service.token = 'saved_test_token'
                service.set(session_only=True)
                public, private = Mock(), Mock()
                public.latest.side_effect = releases.UpdateError('access_required')
                private.latest.return_value = dict(version='99.0.0', notes='private notes')
                with patch.object(app_updates, 'credential', return_value='saved_test_token') as store, \
                        patch.object(app_updates, 'ReleaseClient', side_effect=[public, private]) as client:
                    service._check()
                self.assertEqual([call.args for call in client.call_args_list], [('',), ('saved_test_token',)])
                store.assert_not_called()
                self.assertTrue(service.snapshot()['authenticated'])
                self.assertTrue(service.snapshot()['session_only'])
                self.assertIs(service.client, private)
                self.assertNotIn('saved_test_token', json.dumps(service.snapshot()))

    def test_private_access_can_read_the_saved_store_after_anonymous_denial(self):
        service = app_updates.AppUpdates(); service.set(platform=KEYS[0])
        public, private = Mock(), Mock()
        public.latest.side_effect = releases.UpdateError('access_required')
        private.latest.return_value = None
        with patch.object(app_updates, 'credential', return_value='saved_test_token') as store, \
                patch.object(app_updates, 'ReleaseClient', side_effect=[public, private]):
            service._check()
        store.assert_called_once_with()
        self.assertTrue(service.snapshot()['authenticated'])

    def test_no_release_and_network_errors_never_prompt_for_credentials(self):
        for key in KEYS:
            for error in ('network_error', 'no_release', 'invalid_release'):
                with self.subTest(platform=key, error=error):
                    service = app_updates.AppUpdates(); service.set(platform=key)
                    with patch.object(app_updates, 'credential') as store, \
                            patch.object(app_updates.ReleaseClient, 'latest', side_effect=releases.UpdateError(error)):
                        service._run(service._check)
                    store.assert_not_called()
                    self.assertEqual(service.snapshot()['error'], error)

    def test_private_store_failure_is_actionable_without_exposing_exception(self):
        service = app_updates.AppUpdates(); service.set(platform=KEYS[0])
        with patch.object(app_updates, 'credential', side_effect=OSError('sensitive detail')), \
                patch.object(app_updates.ReleaseClient, 'latest', side_effect=releases.UpdateError('access_required')):
            service._run(service._check)
        self.assertEqual(service.snapshot()['error'], 'credential_error')
        self.assertNotIn('sensitive detail', json.dumps(service.snapshot()))

    def test_failed_recheck_clears_stale_download_offer(self):
        service = app_updates.AppUpdates(); service.set(platform=KEYS[0], latest='99.0.0', notes='stale')
        service.release = dict(version='99.0.0', notes='stale')
        with patch.object(app_updates.ReleaseClient, 'latest', side_effect=releases.UpdateError('network_error')):
            service._run(service._check)
        self.assertIsNone(service.release)
        self.assertEqual(service.snapshot()['latest'], '')
        self.assertEqual(service.snapshot()['notes'], '')
        self.assertEqual(service.download(), dict(error='check_first'))

    def test_assetless_historical_and_future_tags_are_not_native_releases(self):
        for key in KEYS:
            with self.subTest(platform=key):
                client = releases.ReleaseClient('')
                with patch.object(client, 'json', return_value=[dict(tag_name='v1.1.4', assets=[]),
                                                               dict(tag_name='v100.0.0', assets=[])]):
                    with self.assertRaisesRegex(releases.UpdateError, 'no_release'):
                        client.latest(key)

    def test_source_only_tags_do_not_mask_a_complete_platform_update(self):
        for key in KEYS:
            with self.subTest(platform=key):
                release, manifest = release_fixture(key, b'package')
                client = releases.ReleaseClient('')
                with patch.object(client, 'json', side_effect=[
                    [dict(tag_name='v100.0.0', assets=[]), release], manifest]):
                    self.assertEqual(client.latest(key)['version'], '99.0.0')

    def test_other_platform_package_does_not_become_an_update(self):
        for key, other in (KEYS, KEYS[::-1]):
            release, _ = release_fixture(other, b'package')
            with patch.object(releases.ReleaseClient, 'json', return_value=[release]):
                with self.assertRaisesRegex(releases.UpdateError, 'no_release'):
                    releases.ReleaseClient('').latest(key)

    def test_broken_advertised_update_does_not_fall_back_to_an_older_release(self):
        for key in KEYS:
            with self.subTest(platform=key):
                release, manifest = release_fixture(key, b'package')
                manifest['platforms'][key]['sha256'] = 'invalid'
                older, _ = release_fixture(key, b'older', 'v98.0.0')
                with patch.object(releases.ReleaseClient, 'json', side_effect=[[older, release], manifest]):
                    with self.assertRaisesRegex(releases.UpdateError, 'invalid_release'):
                        releases.ReleaseClient('').latest(key)

    def test_current_native_release_does_not_offer_a_downgrade(self):
        for key in KEYS:
            release, _ = release_fixture(key, b'package', 'v' + VERSION)
            with patch.object(releases.ReleaseClient, 'json', return_value=[release]):
                self.assertIsNone(releases.ReleaseClient('').latest(key))


class PublicUpdateTransactions(unittest.TestCase):
    def exercise_update(self, key, rollback=False, corrupt=False):
        with tempfile.TemporaryDirectory(prefix="NUVEL ไทย update '") as temporary:
            folder = Path(temporary).resolve()
            name, files, _ = package_fixture(key, VERSION)
            current = folder / name
            for path, data in files.items():
                target = current / path; target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
            media = folder / 'downloaded.mp4'; media.write_bytes(b'keep media')
            prefs = folder / 'preferences.json'; prefs.write_bytes(b'keep preferences')
            _, _, payload = package_fixture(key)
            release, manifest = release_fixture(key, payload)
            client = releases.ReleaseClient('')
            def transport(request, **kwargs):
                self.assertIsNone(request.get_header('Authorization'))
                prefix = 'https://api.github.com/repos/' + REPOSITORY + '/releases'
                responses = {prefix + '?per_page=20': json.dumps([release]).encode(),
                             prefix + '/assets/1': json.dumps(manifest).encode(),
                             prefix + '/assets/2': b'x' * len(payload) if corrupt else payload}
                return io.BytesIO(responses[request.full_url])
            client.opener = Mock(); client.opener.open.side_effect = transport
            service = app_updates.AppUpdates(); service.set(platform=key)
            # An old saved token must not leak into the public package download.
            service.token = 'expired_saved_token'
            with patch.object(app_updates, 'ReleaseClient', return_value=client), \
                    patch.object(app_updates, 'installed_bundle', return_value=current), \
                    patch.object(installer, 'verify_native') as native, \
                    patch.object(installer, 'restart') as restart:
                service._check()
                self.assertEqual(service.snapshot()['phase'], 'available')
                service._run(service._download)
                if corrupt:
                    self.assertEqual(service.snapshot()['error'], 'invalid_package')
                    self.assertIsNone(service.plan)
                    self.assertFalse(service.stage.exists())
                    native.assert_not_called(); restart.assert_not_called()
                else:
                    self.assertEqual(service.snapshot()['phase'], 'ready')
                    self.assertEqual((current / 'payload.txt').read_text(), VERSION)
                    self.assertTrue(service.request_install()['ok'])
                    if rollback:
                        native.side_effect = RuntimeError('native acceptance failed')
                        with self.assertRaisesRegex(RuntimeError, 'native acceptance failed'):
                            installer.replace_bundle(service.plan)
                    else:
                        installer.replace_bundle(service.plan)
                        installer.check_bundle(current, key, '99.0.0')
                        self.assertEqual((service.stage / 'previous/payload.txt').read_text(), VERSION)
                    restart.assert_called_once_with(current, key)
                self.assertEqual((current / 'payload.txt').read_text(), VERSION if rollback or corrupt else '99.0.0')
                self.assertEqual(media.read_bytes(), b'keep media')
                self.assertEqual(prefs.read_bytes(), b'keep preferences')

    def test_public_download_stage_and_replace_both_platforms(self):
        for key in KEYS:
            with self.subTest(platform=key):
                self.exercise_update(key)

    def test_native_failure_rolls_back_both_platforms(self):
        for key in KEYS:
            with self.subTest(platform=key):
                self.exercise_update(key, rollback=True)

    def test_hash_failure_preserves_both_installations_and_cleans_staging(self):
        for key in KEYS:
            with self.subTest(platform=key):
                self.exercise_update(key, corrupt=True)


if __name__ == '__main__':
    unittest.main()
