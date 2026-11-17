"""Reject damaged mirror evidence using disposable copies, never historical seals."""
import json
from pathlib import Path
import shutil
import tempfile
import unittest
import m06_mirrors as proof


class MirrorGates(unittest.TestCase):
    def test_actual_comparison(self):
        self.assertEqual(len(proof.verify()['cases']), 23)

    def reject(self, relative, mutate):
        original = proof.BASE
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory)
            for name in ('xmage', 'xmage.tar', 'm2', 'preparation.json', 'rust-v11', 'oracle'):
                (base / name).symlink_to(original / name)
            for family in proof.CLASSES:
                destination = base / 'runs' / family
                shutil.copytree(original / 'runs' / family, destination,
                                ignore=shutil.ignore_patterns('compiled'))
                (destination / 'compiled').symlink_to(original / 'runs' / family / 'compiled')
            path = base / relative
            mutate(path)
            proof.BASE = base
            try:
                with self.assertRaises((ValueError, FileNotFoundError)):
                    proof.verify()
            finally:
                proof.BASE = original

    def test_failed_execution(self):
        def mutate(p):
            r = json.loads(p.read_text())
            r['exit_code'] = 1
            p.write_text(json.dumps(r))
        self.reject('runs/control/receipt.json', mutate)

    def test_native_result_drift(self):
        name = next((proof.BASE / 'runs/control/results').glob('*.json')).name
        self.reject('runs/control/results/' + name, lambda p: p.write_bytes(p.read_bytes() + b'\n'))

    def test_native_input_drift(self):
        name = next((proof.BASE / 'runs/talent/inputs').glob('*.json')).name
        self.reject('runs/talent/inputs/' + name, lambda p: p.write_bytes(p.read_bytes() + b'\n'))

    def test_native_junit_drift(self):
        self.reject('runs/cutter/junit.xml', lambda p: p.write_bytes(p.read_bytes() + b'\n'))

    def test_missing_receipt(self):
        self.reject('runs/control/receipt.json', lambda p: p.unlink())

    def test_compiled_inventory_drift(self):
        def mutate(p):
            r = json.loads(p.read_text())
            key = next(iter(r['compiled']))
            r['compiled'][key] = '0' * 64
            p.write_text(json.dumps(r))
        self.reject('runs/control/receipt.json', mutate)


if __name__ == '__main__':
    unittest.main()
