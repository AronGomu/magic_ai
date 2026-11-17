"""Fail-closed receipt tests use synthetic files, never label them native evidence."""
import copy
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import r02
import prepare_r02_native as native


class Receipts(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.out = self.base/'runs/xmage/unit'; self.out.mkdir(parents=True)
        (self.base/'xmage').mkdir()
        r02.save(self.base/'preparation.json', {'pins': r02.read(r02.ROOT/'data/reference-engines.json'), 'sources': {'xmage': {'files': {}}}})
        self.context = {'inputs': r02.inputs(), 'engine': 'xmage', 'preparation_sha256': r02.sha(self.base/'preparation.json')}
        r02.save(self.out/'context.json', self.context)
        (self.out/'maven.log').write_text('synthetic unit test, not execution')
        (self.out/'junit.xml').write_text('<testsuite tests="2" failures="0" errors="0" skipped="0"/>')
        (self.out/'results').mkdir(); (self.out/'inputs').mkdir()
        for name in r02.CASES:
            r02.save(self.out/'results'/(name+'.json'), {'unit': name})
            r02.save(self.out/'inputs'/(name+'.json'), r02.read(r02.ROOT/'fixtures/r02'/(name+'.json')))
        self.receipt = {**self.context, 'exit_code': 0, 'source_unchanged': True,
                        'files': {str(p.relative_to(self.out)): r02.sha(p) for p in self.out.rglob('*') if p.is_file()}}
        (self.out/'compiled').mkdir()
        (self.out/'compiled/unit.class').write_text('synthetic unit data')
        self.receipt['compiled'] = {'compiled/unit.class': r02.sha(self.out/'compiled/unit.class')}
        self.write_receipt()

    def write_receipt(self):
        (self.out/'receipt.json').write_text(__import__('json').dumps(self.receipt))

    def reject(self):
        with self.assertRaises(ValueError): native.validate_native(self.out, 'xmage')

    def test_complete_synthetic_receipt(self):
        self.assertEqual(set(native.validate_native(self.out, 'xmage')), set(r02.CASES))

    def test_result_tampering(self):
        (self.out/'results/mireFallsKeep.json').write_text('{}'); self.reject()

    def test_stale_adapter(self):
        with patch('prepare_r02_native.inputs', return_value={}): self.reject()

    def test_missing_result_not_excused_by_receipt(self):
        self.receipt['files'].pop('results/mireFallsKeep.json'); self.write_receipt(); self.reject()

    def test_skipped_original_not_pass(self):
        (self.out/'junit.xml').write_text('<testsuite tests="2" skipped="1"/>')
        self.receipt['files']['junit.xml'] = r02.sha(self.out/'junit.xml'); self.write_receipt(); self.reject()

    def test_source_tampering(self):
        (self.base/'xmage/unknown.java').write_text('changed'); self.reject()

    def test_compiled_class_tampering(self):
        (self.out/'compiled/unit.class').write_text('changed')
        self.reject()

    def test_failed_native_run(self):
        self.receipt['exit_code'] = 1; self.write_receipt(); self.reject()

    def test_slot_guard_before_build_or_output(self):
        with self.assertRaisesRegex(ValueError, 'M01 owns BUILD'):
            native.run(self.base, 'xmage', 'forbidden', False)
        self.assertFalse((self.base/'runs/xmage/forbidden').exists())

    def test_fixture_change_not_hidden_by_null_defaults(self):
        fixture = r02.read(r02.ROOT/'fixtures/r02/mireFallsKeep.json')
        actual = copy.deepcopy(fixture); actual['opening'] = None
        actual['assertions'][0]['step'] = None
        self.assertTrue(r02.fixture_equal(actual, fixture))
        actual['random_outcomes'] = [1,0]
        self.assertFalse(r02.fixture_equal(actual, fixture))


if __name__ == '__main__': unittest.main()
