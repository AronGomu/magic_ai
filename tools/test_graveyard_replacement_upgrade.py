"""Guard the bounded replay audit against hidden state, choice and header changes."""
import copy
import json
import unittest
from compare_damage_scenarios import ROOT
from verify_graveyard_replacement_upgrade import compare_record, compare_match, OLD_ENGINE, OLD_MATCH, OLD_CONTENT, DAMAGE

class GraveyardReplacementUpgradeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        audit = json.loads((ROOT / "artifacts/bowmasters-boundaries-upgrade-regression/verification.json").read_text())
        cls.records = [json.loads((ROOT / next(r for r in audit["scenarios"] if r["family"] == family)["path"]).read_text()) for family in ("damage", "surgical")]
        cls.match = json.loads((ROOT / audit["featured_match"]["path"]).read_text())
        cls.hashes = {"engine": "new engine", "prior_turns": OLD_CONTENT, "turns": "new content", "damage": DAMAGE}

    def upgrade(self, old):
        new = copy.deepcopy(old)
        new.update(schema=33, engine_source_hash=self.hashes["engine"], content_hash=self.hashes["damage" if old["case"]["flow"] == "DamageBoundary" else "turns"])
        return new

    def test_only_bound_headers_may_differ(self):
        for old in self.records:
            compare_record(old, self.upgrade(old), self.hashes)
            for key in ("schema", "engine_source_hash", "content_hash"):
                for before in (False, True):
                    a, b = copy.deepcopy(old), self.upgrade(old)
                    (a if before else b)[key] = "forged"
                    with self.subTest(key=key, before=before), self.assertRaises(AssertionError):
                        compare_record(a, b, self.hashes)

    def test_states_observations_choices_and_inputs_cannot_change(self):
        old = self.records[1]
        changes = [lambda r: r["checkpoints"][0].update(state_hash="forged"),
                   lambda r: r["checkpoints"][0].update(replacement_prompt={"actor": "One"}),
                   lambda r: r["checkpoints"][0].update(resolution_prompt={"Amass": {"armies": [1]}}),
                   lambda r: r["checkpoints"][0]["observations"][0]["state"].update(life=[1,1]),
                   lambda r: r["checkpoints"][0]["observations"][0]["state"]["public_objects"][0].update(added_subtypes=["Orc"]),
                   lambda r: r["case"].update(decisions=[]), lambda r: r["checkpoints"].pop()]
        for i, change in enumerate(changes):
            new = self.upgrade(old); change(new)
            with self.subTest(change=i), self.assertRaises(AssertionError):
                compare_record(old, new, self.hashes)

    def test_match_headers_events_results_and_embedded_games_are_bound(self):
        old = self.match
        new = copy.deepcopy(old)
        new.update(engine_source_hash=self.hashes["engine"], content_hash=self.hashes["turns"], match_source_hash="new match")
        for event in new["events"]:
            if "Game" in event: event["Game"] = self.upgrade(event["Game"])
        self.assertEqual(compare_match(old, new, self.hashes, "new match"), (3,1819))
        for key in ("engine_source_hash", "content_hash", "match_source_hash", "result", "config", "events"):
            bad = copy.deepcopy(new); bad[key] = [] if key == "events" else "forged"
            with self.subTest(key=key), self.assertRaises(AssertionError):
                compare_match(old, bad, self.hashes, "new match")

if __name__ == "__main__":
    unittest.main()
