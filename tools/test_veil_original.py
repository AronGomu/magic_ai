"""Original test execution is evidence only if every declared case actually passed."""
import copy
import json
import unittest
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT
from verify_veil_original import verify, validate_receipt, validate_xml, HEXPROOF


class VeilOriginalTests(unittest.TestCase):
    def receipt(self):
        return json.loads((ROOT/'artifacts/veil-reference-original/xmage/receipt.json').read_text())

    def test_all_fifteen_originals_passed_but_translations_remain_pending(self):
        result = verify()
        self.assertEqual(result['original_tests_passed'], 15)
        self.assertTrue(all(r['rust_translation'] == 'pending' for r in result['cases']))
        self.assertEqual(result['new_native_comparison_count'], 0)

    def test_forged_or_incomplete_receipts_rejected(self):
        for mutate in [lambda d: d.update(exit_code=1), lambda d: d.update(revision='0'*40),
                       lambda d: d['reports'].pop(), lambda d: d['sources'].clear(),
                       lambda d: d['reports'][0]['cases'][0].update(status='skipped')]:
            bad = self.receipt(); mutate(bad)
            with self.assertRaises(AssertionError): validate_receipt(bad, HEXPROOF)

    def test_junit_duplicates_skips_failures_and_wrong_class_rejected(self):
        receipt = self.receipt(); report = receipt['reports'][0]
        xml = ET.parse(ROOT/report['path']).getroot()
        cls = report['class']; methods = receipt['expected'][cls]
        mutations = [lambda d: d.append(copy.deepcopy(d.findall('testcase')[0])),
                     lambda d: ET.SubElement(d.findall('testcase')[0], 'skipped'),
                     lambda d: ET.SubElement(d.findall('testcase')[0], 'failure'),
                     lambda d: d.findall('testcase')[0].set('classname', 'wrong'),
                     lambda d: d.set('tests', '0')]
        for mutate in mutations:
            bad = copy.deepcopy(xml); mutate(bad)
            with self.assertRaises(AssertionError): validate_xml(bad, cls, methods)


if __name__ == '__main__': unittest.main()
