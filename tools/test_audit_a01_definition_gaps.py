import unittest

from audit_a01_definition_gaps import audit


class DefinitionGapAuditTests(unittest.TestCase):
    def test_front_face_registration_counts_and_sideboard_gaps_remain_visible(self):
        pool = {
            "matrix": {
                "transform": {
                    "name": "Front // Back",
                    "faces": [{"name": "Front"}, {"name": "Back"}],
                    "oracle_definition": {"layout": "transform"},
                },
                "side": {"name": "Side", "faces": []},
            },
            "selected_card_ids": ["transform", "side"],
            "variants": {
                "complete": {"main": {"transform": 1}, "sideboard": {}},
                "gap": {"main": {"transform": 1}, "sideboard": {"side": 1}},
            },
        }
        admission = {
            key: {"resolved": deck, "play_accepted": False}
            for key, deck in pool["variants"].items()
        }
        result = audit(pool, admission, {"Front"})
        self.assertEqual(result["selected_with_definitions"], 1)
        self.assertEqual(result["variants_by_missing_definition_count"], {0: 1, 1: 1})
        self.assertEqual(result["frozen_admission_accepted_variants"], 0)
        self.assertEqual(result["single_definition_gaps"], [
            {"identity": "side", "name": "Side", "variants": ["gap"]},
        ])
        self.assertEqual(audit(pool, admission, {"Back"})["definition_complete_variants"], 0)
        pool["matrix"]["transform"]["oracle_definition"]["layout"] = "split"
        self.assertEqual(audit(pool, admission, {"Front"})["definition_complete_variants"], 0)
        self.assertEqual(audit(pool, admission, {"Front // Back"})["definition_complete_variants"], 1)

        admission["gap"]["resolved"] = pool["variants"]["complete"]
        with self.assertRaisesRegex(ValueError, "differs from the admission inventory"):
            audit(pool, admission, {"Front"})


    def test_shared_missing_sets_group_variants_across_main_and_sideboard(self):
        variants = {
            "z": {"main": {"b": 4}, "sideboard": {"a": 1}},
            "a": {"main": {"a": 2}, "sideboard": {"b": 3}},
            "b": {"main": {"a": 4}, "sideboard": {}},
        }
        pool = {
            "matrix": {
                "a": {"name": "Second", "faces": []},
                "b": {"name": "First", "faces": []},
            },
            "selected_card_ids": ["a", "b"],
            "variants": variants,
        }
        admission = {
            key: {"resolved": deck, "play_accepted": False}
            for key, deck in variants.items()
        }
        result = audit(pool, admission, set())
        self.assertEqual(result["missing_definition_impact"], [
            {"identity": "a", "name": "Second", "affected_variants": 3,
             "variants_completed_by_definition": 1,
             "variants_by_missing_definition_count": {1: 1, 2: 2}},
            {"identity": "b", "name": "First", "affected_variants": 2,
             "variants_completed_by_definition": 0,
             "variants_by_missing_definition_count": {2: 2}},
        ])
        self.assertEqual(result["multi_definition_gap_groups"], [{
            "missing": [
                {"identity": "b", "name": "First"},
                {"identity": "a", "name": "Second"},
            ],
            "variants": ["a", "z"],
        }])
        result = audit(pool, admission, {"First"})
        self.assertEqual(result["multi_definition_gap_groups"], [])
        self.assertEqual(result["single_definition_gaps"], [
            {"identity": "a", "name": "Second", "variants": ["a", "b", "z"]},
        ])
