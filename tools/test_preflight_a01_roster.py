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
    def test_runtime_name_collision_spans_both_zones(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = root / "runner"
            runner.write_text('#!/bin/sh\n[ "$1" = deck-definitions ] || exit 2\nprintf "Shared\\n"\n')
            runner.chmod(0o755)
            variant = {"main": {"first": 60}, "sideboard": {"second": 1}}
            pool = {
                "matrix": {key: {"name": "Shared", "faces": []} for key in ("first", "second")},
                "selected_card_ids": ["first", "second"],
                "variants": {"collision": variant},
            }
            (root / "pool.json").write_text(json.dumps(pool))
            (root / "admission.json").write_text(json.dumps({
                "collision": {"resolved": variant, "play_accepted": False},
            }))
            with patch.multiple(preflight, ROOT=root, FROZEN=root):
                with patch.object(sys, "argv", ["preflight", str(runner)]):
                    with self.assertRaisesRegex(ValueError, "Colliding runtime deck names for variant collision"):
                        preflight.main()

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
