"""Synthetic provenance-layer adversaries; no native execution/translation credit."""
import tempfile
import unittest
from pathlib import Path
from compare_damage_scenarios import sha
from verify_veil_exact_originals import check_loaded, required_loaded_classes


class ExactOriginalProvenanceTests(unittest.TestCase):
    def test_every_loaded_original_companion_backend_and_observer_is_required(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'Synthetic.class'
            path.write_bytes(b'only-a-unit-fixture')
            for method in ('test_AI_MustTargetOnlyValid_2', 'veilOfSummerOpponentCantTargetTest'):
                path.write_bytes(b'only-a-unit-fixture')
                classes = required_loaded_classes(method)
                binaries = {name: [path] for name in classes}
                loaded = {name: sha(path) for name in classes}
                check_loaded(method, loaded, binaries)
                for name in classes:
                    incomplete = dict(loaded)
                    incomplete.pop(name)
                    with self.assertRaises(ValueError):
                        check_loaded(method, incomplete, binaries)
                    changed = dict(loaded)
                    changed[name] = '0' * 64
                    with self.assertRaises(ValueError):
                        check_loaded(method, changed, binaries)
                path.write_bytes(b'drift-after-execution')
                with self.assertRaises(ValueError):
                    check_loaded(method, loaded, binaries)

class OpponentHarnessDispositionTests(unittest.TestCase):
    """Real retained traces with adversarial mutations; never new execution credit."""
    @classmethod
    def setUpClass(cls):
        import json
        from compare_damage_scenarios import ROOT
        from veil_exact_projection import project
        cls.base=ROOT/'artifacts/veil/exact-originals-01'
        cls.native=json.loads((cls.base/'runs/third/results/veilOfSummerOpponentCantTargetTest.json').read_text())
        cls.projection=[project(row) for row in cls.native['checkpoints']]
        cls.rust=json.loads((ROOT/'artifacts/veil/exact-rust-05/results/veilOfSummerOpponentCantTargetTest.json').read_text())

    def test_narrow_disposition_has_zero_credit_and_legal_rejections_agree(self):
        from veil_opponent_disposition import adjudicate,helper_pins,DISPOSITION
        result=adjudicate(self.native,self.projection,self.rust)
        self.assertEqual(DISPOSITION,'original assertion passes but scripted illegal announcement is not a valid legal-play translation')
        self.assertTrue(result['legal_play_agreement'])
        self.assertTrue(result['original_final_assertions_agree'])
        self.assertEqual(result['original_translation_credit'],0)
        self.assertFalse(result['exact_translation'])
        self.assertFalse(result['waived_valid_rules_behavior'])
        self.assertEqual(result['native_legal_candidates'],['Two'])
        self.assertEqual(result['rust_legal_candidates'],['Two'])
        helper_pins(self.base)

    def test_any_additional_native_or_rust_difference_fails_closed(self):
        import copy
        from veil_opponent_disposition import adjudicate
        for mutate in [lambda p:p[15]['discard_targets'].append('One'),
                       lambda p:p[16]['stack'][0].update(targets=['Two']),
                       lambda p:p[17]['hands'][0].clear(),
                       lambda p:p[18]['graveyards'][0].append('Memnite'),
                       lambda p:p.append(copy.deepcopy(p[-1]))]:
            projection=copy.deepcopy(self.projection);mutate(projection)
            with self.assertRaises(ValueError):adjudicate(self.native,projection,self.rust)
        for mutate in [lambda r:r.update(exact=True),
                       lambda r:r['projection'][-1]['battlefield'][0].update(tapped=not r['projection'][-1]['battlefield'][0]['tapped']),
                       lambda r:r['retained_disagreement'].update(error='Payment'),
                       lambda r:r['retained_disagreement'].update(after_sha256='0'*64),
                       lambda r:r['retained_disagreement']['action']['ActivateLoyalty'].update(source=999),
                       lambda r:r['recording']['checkpoints'][33]['priority_prompt']['loyalty_actions'].append(r['retained_disagreement']['action'])]:
            rust=copy.deepcopy(self.rust);mutate(rust)
            with self.assertRaises(ValueError):adjudicate(self.native,self.projection,rust)

    def test_frozen_helper_source_class_rules_and_disposition_cannot_drift(self):
        import copy
        from veil_opponent_disposition import contract,helper_pins,adjudicate
        frozen=contract()
        for mutate in [lambda p:p['native_pin'].update(revision='0'*40),
                       lambda p:next(iter(p['native_helpers'].values())).update(source_sha256='0'*64),
                       lambda p:p['retained_compiled_classes'].update({next(iter(p['retained_compiled_classes'])):'0'*64}),
                       lambda p:p['rules'].update(sha256='0'*64)]:
            changed=copy.deepcopy(frozen);mutate(changed)
            with self.assertRaises(ValueError):helper_pins(self.base,changed)
        changed=copy.deepcopy(frozen);changed['disposition']='waive mismatch'
        with self.assertRaises(ValueError):adjudicate(self.native,self.projection,self.rust,changed)

    def test_signature_refresh_cannot_hide_new_legality_or_final_state_differences(self):
        import copy
        from veil_opponent_disposition import adjudicate,contract,digest
        projection=copy.deepcopy(self.projection)
        projection[-1]['hands'][0].clear()
        pins=copy.deepcopy(contract());pins['signature']['native_projection_sha256']=digest(projection)
        with self.assertRaises(ValueError):adjudicate(self.native,projection,self.rust,pins)
        projection=copy.deepcopy(self.projection);rust=copy.deepcopy(self.rust)
        projection[15]['discard_targets']=['One','Two'];rust['projection'][15]['discard_targets']=['One','Two']
        pins=copy.deepcopy(contract());pins['signature']['native_projection_sha256']=digest(projection);pins['signature']['rust_projection_sha256']=digest(rust['projection'])
        with self.assertRaises(ValueError):adjudicate(self.native,projection,rust,pins)


if __name__ == '__main__':
    unittest.main()
