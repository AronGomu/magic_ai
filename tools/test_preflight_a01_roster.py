import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import preflight_a01_roster as preflight


class FrozenRosterPreflightTests(unittest.TestCase):
    def test_missing_definitions_block_qualified_preflight(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = root / "runner"
            runner.write_text('#!/bin/sh\n[ "$1" = deck-definitions ]\n')
            runner.chmod(0o755)
            catalogue = root / "catalogue.json"
            catalogue.write_text('{"cards":{}}\n')
            inventory = json.loads((preflight.FROZEN / "admission.json").read_bytes())
            for options, expected_mode, expected_exit in [
                ([], "development", 0),
                (["--catalogue", str(catalogue)], "qualified", 1),
            ]:
                with self.subTest(mode=expected_mode), redirect_stdout(io.StringIO()) as output:
                    with patch.object(sys, "argv", ["preflight", str(runner), *options]):
                        self.assertEqual(preflight.main(), expected_exit)
                    report = json.loads(output.getvalue())
                    self.assertEqual(report["mode"], expected_mode)
                    self.assertEqual(report["definition_complete_variants"], 0)
                    self.assertEqual(report["variants"], {})
                    self.assertEqual(
                        report["variants_blocked_by_missing_definitions"].keys(), inventory.keys()
                    )


if __name__ == "__main__":
    unittest.main()
