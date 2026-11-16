"""A versioned projection fixes zone reporting without hiding raw native evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha, validate_variant


VARIANT = 'authoritative-zones'


class ReplicateZoneProjectionTests(unittest.TestCase):
    def inputs(self):
        return {p.name: sha(p) for p in (ROOT / 'fixtures/replicate').glob('*.json')}

    def test_zone_variant_receipts_bind_native_outputs_and_reject_tampering(self):
        inputs = self.inputs()
        self.assertEqual(len(inputs), 8)
        values, _ = reference_results(ROOT, 'forge', inputs, 'replicate', VARIANT)
        legacy, _ = reference_results(ROOT, 'forge', inputs, 'replicate')
        self.assertEqual(values, legacy)
        paths = list((ROOT / 'artifacts/differential/replicate/authoritative-zones/xmage').glob('*.json'))
        paths += [ROOT / 'tools/adapters/xmage/MagicAiReplicateZonesAdapterTest.java',
                  ROOT / 'artifacts/reference-tests/xmage-replicate-authoritative-zones-adapter.log',
                  ROOT / 'artifacts/reference-tests/TEST-org.mage.test.magicai.MagicAiReplicateZonesAdapterTest.xml']
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for path in paths + [ROOT / 'data/reference-engines.json']:
                dest = root / path.relative_to(ROOT)
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, dest)
            values, _ = reference_results(root, 'xmage', inputs, 'replicate', VARIANT)
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                dest = root / path.relative_to(ROOT)
                original = dest.read_bytes()
                dest.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(root, 'xmage', inputs, 'replicate', VARIANT)
                dest.write_bytes(original)

    def test_all_eight_projections_match_without_changing_legacy_reports(self):
        old = json.loads((ROOT / 'artifacts/differential/replicate-comparison.json').read_text())
        current = json.loads((ROOT / 'artifacts/differential/replicate-authoritative-zones-comparison.json').read_text())
        self.assertEqual(current['projection_variant'], VARIANT)
        self.assertEqual(sum(row['equal'] for row in old['cases']), 7)
        self.assertEqual(len(current['cases']), 8)
        for row in current['cases']:
            self.assertTrue(row['equal'])
            record = json.loads((ROOT / row['rust_recording']).read_text())
            self.assertEqual(sha(ROOT / row['rust_recording']), row['rust_recording_sha256'])
            actual = normalize(record, 'replicate')
            self.assertTrue(compare(actual, row['references'])['equal'])
            previous = next(c for c in old['cases'] if c['scenario'] == row['scenario'])
            self.assertEqual(actual, previous['actual'])
            self.assertEqual(row['references']['forge'], previous['references']['forge'])
            if row['scenario'] != 'consignOriginalGone':
                self.assertEqual(row['references']['xmage'], previous['references']['xmage'])
                continue
            self.assertEqual({d['path'] for d in compare(row['references']['xmage'],
                             {'legacy': previous['references']['xmage']})['differences']['legacy']},
                             {'/after_copies/players/0/exile', '/players/0/exile'})
            for checkpoint in (actual, actual['after_copies']):
                self.assertEqual(checkpoint['players'][0]['exile'], ['Consign to Memory', 'Hydroblast'])
            # A lost physical original, a missing cost card or an extra stale
            # copy must all fail the corrected exact comparison.
            for names in (['Hydroblast'], ['Consign to Memory'],
                          ['Consign to Memory', 'Consign to Memory', 'Hydroblast']):
                for phase in (None, 'after_copies'):
                    changed = copy.deepcopy(actual)
                    (changed if phase is None else changed[phase])['players'][0]['exile'] = names
                    self.assertFalse(compare(changed, row['references'])['equal'])
            changed = copy.deepcopy(actual)
            changed['copy_requests'][0]['targets'] = []
            self.assertFalse(compare(changed, row['references'])['equal'])

    def test_raw_zone_diagnostics_keep_the_stale_copy_and_real_original_distinct(self):
        path = ROOT / 'artifacts/reference-tests/TEST-org.mage.test.magicai.MagicAiReplicateZonesAdapterTest.xml'
        suite = ET.parse(path).getroot()
        self.assertEqual({k: int(suite.attrib[k]) for k in ('tests', 'failures', 'errors', 'skipped')},
                         {'tests': 8, 'failures': 0, 'errors': 0, 'skipped': 0})
        entries = [json.loads(line.removeprefix('EXILE_ZONE ')) for node in suite.iter('system-out')
                   for line in (node.text or '').splitlines() if line.startswith('EXILE_ZONE ')]
        omitted = [e for e in entries if not e['included']]
        self.assertEqual(len(omitted), 2)
        self.assertEqual([e['zone'] for e in omitted], ['STACK', 'OUTSIDE'])
        self.assertEqual(omitted[0]['id'], omitted[1]['id'])
        self.assertTrue(all(e['copy'] and e['scenario'] == 'consignOriginalGone' for e in omitted))
        originals = [e for e in entries if e['scenario'] == 'consignOriginalGone'
                     and e['name'] == 'Consign to Memory' and e['included']]
        self.assertEqual(len(originals), 2)
        self.assertTrue(all(not e['copy'] and e['id'] != omitted[0]['id'] for e in originals))
        self.assertTrue(all(e['included'] == (e['zone'] == 'EXILED') for e in entries))
        # Original diagnosis and its original adapter/report remain hash-valid.
        diagnosis = json.loads((ROOT / 'artifacts/differential/replicate-exile-diagnosis.json').read_text())
        for path, digest in diagnosis['sources'].items():
            self.assertEqual(sha(ROOT / path), digest)
        self.assertEqual(sha(ROOT / diagnosis['comparison']), diagnosis['comparison_sha256'])
        evidence = diagnosis['runtime_evidence']
        self.assertEqual(sha(ROOT / evidence['report']), evidence['report_sha256'])

    def test_unrecognized_or_inapplicable_projection_variants_fail_closed(self):
        for family, variant in [('replicate', 'ignore-copies'), ('force', VARIANT), ('price', VARIANT)]:
            with self.assertRaises(ValueError):
                validate_variant(family, variant)


if __name__ == '__main__':
    unittest.main()
