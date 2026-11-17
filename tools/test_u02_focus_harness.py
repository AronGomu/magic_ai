import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from u02_isolated_window import isolated_environment, main


class IsolatedWindowTests(unittest.TestCase):
    def arguments(self, root):
        return ["--output", str(root / "attempt"), "--probe", "/missing/u02_window_smoke", "--worker", "/missing/mtg-desktop-worker", "--config", "/missing/config.json"]

    def test_missing_tools_never_launch_even_with_execute(self):
        with tempfile.TemporaryDirectory() as temp, patch("u02_isolated_window.shutil.which", return_value=None), patch("u02_isolated_window.subprocess.Popen") as spawn, patch("u02_isolated_window.subprocess.run") as run:
            root = Path(temp)
            self.assertEqual(main(self.arguments(root) + ["--execute"]), 77)
            spawn.assert_not_called(); run.assert_not_called()
            self.assertFalse(json.loads((root / "attempt/receipt.json").read_text())["executed"])

    def test_default_is_preflight_and_never_launches(self):
        with tempfile.TemporaryDirectory() as temp, patch("u02_isolated_window.shutil.which", side_effect=lambda name: "/usr/bin/" + name), patch("u02_isolated_window.subprocess.Popen") as spawn, patch("u02_isolated_window.subprocess.run") as run:
            self.assertEqual(main(self.arguments(Path(temp))), 0)
            spawn.assert_not_called(); run.assert_not_called()

    def test_environment_is_allowlisted_and_input_is_local(self):
        env = isolated_environment(Path("/private/new"), ":12345", Path("/private/bin/mtg-desktop-worker"))
        self.assertEqual(env["DISPLAY"], ":12345")
        self.assertEqual(env["XAUTHORITY"], "/private/new/authority")
        self.assertEqual(env["XDG_RUNTIME_DIR"], "/private/new/runtime")
        for key in ("WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DBUS_SESSION_BUS_ADDRESS", "HYPRLAND_INSTANCE_SIGNATURE", "YDOTOOL_SOCKET"):
            self.assertNotIn(key, env)


if __name__ == "__main__":
    unittest.main()
