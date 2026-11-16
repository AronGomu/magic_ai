"""Receipt integrity for the original Dauthi reference tests."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from verify_dauthi_original import verify


class DauthiOriginalTests(unittest.TestCase):
    def test_three_original_methods_pass_with_bound_source_and_reports(self):
        self.assertEqual(verify()['original_xmage_tests_passed'], 3)

    def test_receipt_status_and_report_must_match_the_bound_summary(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            base = root / 'artifacts/dauthi-reference-original'
            shutil.copytree(ROOT / 'artifacts/dauthi-reference-original', base)
            receipt = base / 'xmage/receipt.json'
            original = json.loads(receipt.read_text())
            for key, value in [('exit_code', 1), ('tracked_sources_unchanged', False), ('duplicate_cases', 1), ('expected', {})]:
                bad = copy.deepcopy(original)
                bad[key] = value
                receipt.write_text(json.dumps(bad))
                summary = json.loads((base / 'summary.json').read_text())
                summary['receipts']['xmage']['sha256'] = sha(receipt)
                (base / 'summary.json').write_text(json.dumps(summary))
                with self.assertRaises(AssertionError):
                    verify(root)

    def test_rehashed_xml_cannot_omit_duplicate_or_skip_a_method(self):
        for mutation in ('omit', 'duplicate', 'skip'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                base = root / 'artifacts/dauthi-reference-original'
                shutil.copytree(ROOT / 'artifacts/dauthi-reference-original', base)
                receipt_path = base / 'xmage/receipt.json'
                receipt = json.loads(receipt_path.read_text())
                path = root / receipt['reports'][0]['path']
                xml = ET.parse(path).getroot()
                cases = xml.findall('testcase')
                if mutation == 'omit':
                    xml.remove(cases[0])
                elif mutation == 'duplicate':
                    cases[0].set('name', cases[1].attrib['name'])
                else:
                    ET.SubElement(cases[0], 'skipped')
                path.write_bytes(ET.tostring(xml))
                receipt['reports'][0]['sha256'] = sha(path)
                receipt_path.write_text(json.dumps(receipt))
                summary = json.loads((base / 'summary.json').read_text())
                summary['receipts']['xmage']['sha256'] = sha(receipt_path)
                (base / 'summary.json').write_text(json.dumps(summary))
                with self.assertRaises(AssertionError):
                    verify(root)


if __name__ == '__main__':
    unittest.main()
