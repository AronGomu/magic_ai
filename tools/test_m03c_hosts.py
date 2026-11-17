"""Check the host-test isolation envelope without launching a GUI or compiler."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import run_m03c_hosts as hosts

class IsolationTests(unittest.TestCase):
    def test_host_endpoints_are_not_inherited_and_surface_is_empty(self):
        with tempfile.TemporaryDirectory() as tmp:
            destination=Path(tmp)/'package'
            def fake_build(package):
                env=hosts.base.environment()
                for key in ['DISPLAY','WAYLAND_DISPLAY','XAUTHORITY','DBUS_SESSION_BUS_ADDRESS']:
                    self.assertNotIn(key,env)
                runtime=Path(env['XDG_RUNTIME_DIR'])
                self.assertEqual(list(runtime.iterdir()),[])
                self.assertEqual(runtime.stat().st_mode & 0o777,0o700)
                self.assertNotEqual(env['HOME'],os.environ['HOME'])
                self.assertTrue(Path(env['HOME']).is_relative_to(Path(tmp)))
                package.mkdir();(package/'receipt.json').write_text('{}')
                return 0
            endpoints=dict(DISPLAY='host:0',WAYLAND_DISPLAY='host-wayland',XAUTHORITY='/host/auth',DBUS_SESSION_BUS_ADDRESS='host-bus',XDG_RUNTIME_DIR='/host/runtime')
            with patch.dict(os.environ,endpoints),patch.object(hosts.base,'build',side_effect=fake_build),patch.object(hosts.base,'environment'):
                self.assertEqual(hosts.execute('build',destination,None,None),0)
            context=json.loads((Path(tmp)/'package-isolation/context.json').read_text())
            self.assertEqual(context['environment']['QT_QPA_PLATFORM'],'offscreen')
