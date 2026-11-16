"""Reject altered upstream execution evidence, including duplicate or skipped cases."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from verify_death_boundary_references import verify


class DeathBoundaryReferenceTests(unittest.TestCase):
    def test_all_original_methods_have_verified_passing_reports(self):
        self.assertEqual(verify(), {'xmage': 5, 'forge': 0})

    def test_modified_receipts_xml_and_sources_are_rejected(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            base = root / 'artifacts/death-boundary-reference-original'
            shutil.copytree(ROOT / base.relative_to(root), base)
            (root / 'data').mkdir()
            shutil.copy2(ROOT / 'data/reference-engines.json', root / 'data/reference-engines.json')
            path = base / 'xmage/receipt.json'
            original = json.loads(path.read_text())
            summary_path = base / 'summary.json'
            summary = json.loads(summary_path.read_text())

            def replace(receipt):
                path.write_text(json.dumps(receipt))
                summary['receipts']['xmage']['sha256'] = sha(path)
                summary_path.write_text(json.dumps(summary))

            for key in ('revision', 'exit_code', 'expected', 'sources', 'reports', 'log_sha256'):
                bad = copy.deepcopy(original)
                bad[key] = 'forged'
                replace(bad)
                with self.subTest(key=key), self.assertRaises((AssertionError, AttributeError)):
                    verify(root)
            replace(original)
            xml_path = root / original['reports'][0]['path']
            raw = xml_path.read_bytes()
            for mutation in ('duplicate', 'missing', 'skipped'):
                xml = ET.fromstring(raw)
                cases = xml.findall('testcase')
                if mutation == 'duplicate':
                    cases[1].set('name', cases[0].attrib['name'])
                elif mutation == 'missing':
                    xml.remove(cases[0])
                else:
                    ET.SubElement(cases[0], 'skipped')
                xml_path.write_bytes(ET.tostring(xml))
                bad = copy.deepcopy(original)
                bad['reports'][0]['sha256'] = sha(xml_path)
                replace(bad)
                with self.assertRaises(AssertionError):
                    verify(root)
            xml_path.write_bytes(raw)
            replace(original)
            source = root / next(iter(original['sources'].values()))['archive']
            source.write_bytes(source.read_bytes() + b'changed')
            with self.assertRaises(AssertionError):
                verify(root)


if __name__ == '__main__':
    unittest.main()
