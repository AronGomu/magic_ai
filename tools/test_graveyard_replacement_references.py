"""Reject missing, duplicated or skipped original replacement tests."""
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from verify_graveyard_replacement_references import verify

class GraveyardReplacementReferenceTests(unittest.TestCase):
    def test_original_23_tests_are_hash_bound_and_pass(self):
        self.assertEqual(verify(),{'xmage':21,'forge':2})

    def test_rehashed_missing_duplicate_and_skipped_cases_are_rejected(self):
        for mutation in ('missing','duplicate','skipped'):
            with self.subTest(mutation=mutation),tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/'artifacts/graveyard-replacement-reference-original'
                shutil.copytree(ROOT/'artifacts/graveyard-replacement-reference-original',base)
                (root/'data').mkdir();shutil.copy2(ROOT/'data/reference-engines.json',root/'data/reference-engines.json')
                receipt_path=base/'xmage/receipt.json';receipt=json.loads(receipt_path.read_text())
                row=next(r for r in receipt['reports'] if len(r['cases'])>1)
                path=root/row['path'];xml=ET.parse(path);suite=xml.getroot();cases=suite.findall('testcase')
                if mutation=='missing':suite.remove(cases[-1])
                elif mutation=='duplicate':cases[1].set('name',cases[0].attrib['name'])
                else:ET.SubElement(cases[0],'skipped')
                xml.write(path);row['sha256']=sha(path);receipt_path.write_text(json.dumps(receipt))
                summary_path=base/'summary.json';summary=json.loads(summary_path.read_text());summary['receipts']['xmage']['sha256']=sha(receipt_path);summary_path.write_text(json.dumps(summary))
                with self.assertRaises(AssertionError):verify(root)

if __name__=='__main__':unittest.main()
