"""The counter prerequisite may change source identity only on old scenarios."""
import copy
import json
import unittest

from compare_damage_scenarios import ROOT
from verify_counters_upgrade import compare_record, compare_match


class CounterUpgradeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        baseline = json.loads((ROOT / "artifacts/surgical-evidence.json").read_text())
        combined = json.loads((ROOT / baseline["combined_native_report"]).read_text())
        cls.old = json.loads((ROOT / combined["scenarios"][-1]["path"]).read_text())
        cls.old_match = json.loads((ROOT / baseline["featured_match"]["path"]).read_text())
        cls.prior = baseline["engine_source_hash"]
        cls.current = "new-test-fingerprint"

    def upgraded(self):
        new = copy.deepcopy(self.old)
        new["engine_source_hash"] = self.current
        return new

    def test_only_fingerprint_changes_are_accepted(self):
        compare_record(self.old, self.upgraded(), self.prior, self.current)

    def test_wrong_headers_and_state_changes_are_rejected(self):
        changes = [lambda r: r.update(schema=31),
                   lambda r: r.update(engine_source_hash="forged"),
                   lambda r: r.update(content_hash="forged"),
                   lambda r: r["checkpoints"][0].update(state_hash="forged"),
                   lambda r: r["checkpoints"][0].update(resolution_prompt={"Forged": {}}),
                   lambda r: r["checkpoints"][0]["observations"][0]["state"]["public_objects"][0].update(counters={"PlusOnePlusOne": 1}),
                   lambda r: r["case"].update(decisions=[]),
                   lambda r: r["checkpoints"].pop()]
        for i, change in enumerate(changes):
            with self.subTest(mutation=i):
                new = self.upgraded()
                change(new)
                with self.assertRaises(AssertionError):
                    compare_record(self.old, new, self.prior, self.current)
        with self.assertRaises(AssertionError):
            compare_record(self.old, self.upgraded(), "wrong baseline", self.current)

    def test_match_events_and_results_are_preserved(self):
        new = copy.deepcopy(self.old_match)
        new["engine_source_hash"] = self.current
        for event in new["events"]:
            if "Game" in event:
                event["Game"]["engine_source_hash"] = self.current
        self.assertEqual(compare_match(self.old_match, new, self.prior, self.current), (3, 1819))
        for key in ("result", "config", "match_source_hash", "content_hash"):
            with self.subTest(key=key):
                bad = copy.deepcopy(new)
                bad[key] = "forged"
                with self.assertRaises(AssertionError):
                    compare_match(self.old_match, bad, self.prior, self.current)


if __name__ == "__main__":
    unittest.main()
