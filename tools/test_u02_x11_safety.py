"""No windows: reject unsafe prerequisites before any display operation."""
import hashlib
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from u02_x11_window import Session


class X11SafetyTests(unittest.TestCase):
    def frozen(self, root, digest=None):
        frozen = root / 'frozen'
        frozen.mkdir()
        payload = b'not executed'
        (frozen / 'mtg-play').write_bytes(payload)
        (frozen / 'manifest.json').write_text(json.dumps({'binaries': {'mtg-play': {'sha256': digest or hashlib.sha256(payload).hexdigest()}}}))
        return frozen

    def test_inherited_desktop_endpoints_are_not_used(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            frozen = self.frozen(root)
            with patch.dict(os.environ, {'DISPLAY': ':0', 'WAYLAND_DISPLAY': 'host', 'XAUTHORITY': '/host/auth', 'DBUS_SESSION_BUS_ADDRESS': 'unix:path=/host/bus'}), patch('u02_x11_window.subprocess.Popen') as spawn:
                session = Session(root / 'attempt', root / 'tools', frozen)
                self.assertNotEqual(session.env['DISPLAY'], ':0')
                self.assertEqual(session.env['XAUTHORITY'], str(root / 'attempt/authority'))
                for name in ('WAYLAND_DISPLAY', 'DBUS_SESSION_BUS_ADDRESS', 'WAYLAND_SOCKET', 'HYPRLAND_INSTANCE_SIGNATURE'):
                    self.assertNotIn(name, session.env)
                spawn.assert_not_called()

    def test_binary_substitution_refused_before_launch(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            frozen = self.frozen(root, '0' * 64)
            with patch('u02_x11_window.subprocess.Popen') as spawn, self.assertRaises(AssertionError):
                Session(root / 'attempt', root / 'tools', frozen)
            spawn.assert_not_called()

    def test_existing_receipt_directory_refused(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            frozen = self.frozen(root)
            attempt = root / 'attempt'
            attempt.mkdir()
            with patch('u02_x11_window.subprocess.Popen') as spawn, self.assertRaises(FileExistsError):
                Session(attempt, root / 'tools', frozen)
            spawn.assert_not_called()


if __name__ == '__main__':
    unittest.main()
