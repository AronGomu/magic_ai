"""The schema audit and playback verifier must reject forged draw history."""
import copy
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from compare_damage_scenarios import ROOT


class DrawUpgradeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        audit = json.loads((ROOT / "artifacts/counters-upgrade-regression/verification.json").read_text())
        cls.old = json.loads((ROOT / audit["scenarios"][0]["path"]).read_text())
        match = json.loads((ROOT / audit["featured_match"]["path"]).read_text())
        for event in match["events"]:
            if "Game" not in event:
                continue
            record = event["Game"]
            if any(cp["observations"][0]["turn"] and cp["observations"][0]["turn"]["step"] == "Draw"
                   for cp in record["checkpoints"]):
                cls.draw_old = record
                break
        else:
            raise AssertionError("Missing prior draw-step match game")

    def invoke(self, source, output):
        return subprocess.run([str(ROOT / "artifacts/checkpoint-archives/draws/binaries/audit_draw_upgrade"), str(source), str(output)],
                              cwd=ROOT, capture_output=True)

    def test_audit_rejects_changed_old_headers_hashes_and_observations(self):
        changes = [lambda r: r.update(schema=29), lambda r: r.update(engine_source_hash="wrong"),
                   lambda r: r.update(content_hash="wrong"),
                   lambda r: r["checkpoints"][0].update(state_hash="wrong"),
                   lambda r: r["checkpoints"][0]["observations"][0]["state"].update(life=[1, 1])]
        with tempfile.TemporaryDirectory() as td:
            source, output = Path(td) / "old.json", Path(td) / "new.json"
            source.write_text(json.dumps(self.old))
            result = self.invoke(source, output)
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            self.assertEqual(json.loads(output.read_text())["schema"], 31)
            output.unlink()
            for i, change in enumerate(changes):
                bad = copy.deepcopy(self.old)
                change(bad)
                source.write_text(json.dumps(bad))
                with self.subTest(mutation=i):
                    self.assertNotEqual(self.invoke(source, output).returncode, 0)
                    self.assertFalse(output.exists())

    def test_current_playback_rejects_missing_or_forged_public_draw_history(self):
        with tempfile.TemporaryDirectory() as td:
            source, output, corrupt = (Path(td) / name for name in ("old.json", "new.json", "bad.json"))
            source.write_text(json.dumps(self.draw_old))
            result = self.invoke(source, output)
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            # Audit the immutable historical transition, then replay its input with today's engine.
            case = Path(td) / "case.json"
            case.write_text(json.dumps(json.loads(output.read_text())["case"]))
            output.unlink()
            runner = str(ROOT / "target/debug/mtg-runner")
            subprocess.run([runner, "rules-scenario", str(case), str(output)], cwd=ROOT, check=True, capture_output=True)
            subprocess.run([runner, "rules-verify", str(output)], cwd=ROOT, check=True, capture_output=True)
            current = json.loads(output.read_text())
            index = next(i for i, c in enumerate(current["checkpoints"])
                         if c["observations"][0]["turn"] and "draws_this_draw_step" in c["observations"][0]["turn"])
            for value in ([5, 5], None):
                bad = copy.deepcopy(current)
                turn = bad["checkpoints"][index]["observations"][0]["turn"]
                if value is None:
                    del turn["draws_this_draw_step"]
                else:
                    turn["draws_this_draw_step"] = value
                corrupt.write_text(json.dumps(bad))
                result = subprocess.run([str(ROOT / "target/debug/mtg-runner"), "rules-verify", str(corrupt)],
                                        cwd=ROOT, capture_output=True)
                self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
