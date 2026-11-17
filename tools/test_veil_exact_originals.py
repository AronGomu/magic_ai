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


if __name__ == '__main__':
    unittest.main()
