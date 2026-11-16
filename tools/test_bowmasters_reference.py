import copy
import json
import unittest
import xml.etree.ElementTree as ET

from compare_damage_scenarios import ROOT
from verify_bowmasters_reference import PROBES, verify, verify_report


class BowmastersReferenceTests(unittest.TestCase):
    def test_preserved_native_reports_and_sources(self):
        receipt = json.loads((ROOT / "artifacts/bowmasters-reference-inspection.json").read_text())
        self.assertEqual(verify(receipt), {"original_passes": 20, "project_authored_xmage_passes": 9})
        for key in ("native_pins", "evidence"):
            bad = copy.deepcopy(receipt)
            bad[key][next(iter(bad[key]))] = "corrupted"
            with self.assertRaises(ValueError):
                verify(bad)

    def test_skips_failures_errors_and_missing_or_duplicate_probes_rejected(self):
        root = ET.parse(ROOT / "artifacts/reference-tests/TEST-bowmasters-boundary.xml").getroot()
        self.assertEqual(verify_report(root, PROBES), 9)
        for tag in ("skipped", "failure", "error"):
            bad = copy.deepcopy(root)
            ET.SubElement(bad.find("testcase"), tag)
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                verify_report(bad, PROBES)
        bad = copy.deepcopy(root)
        bad.remove(bad.find("testcase"))
        with self.assertRaises(ValueError):
            verify_report(bad, PROBES)
        bad = copy.deepcopy(root)
        bad.findall("testcase")[1].attrib["name"] = bad.findall("testcase")[0].attrib["name"]
        with self.assertRaises(ValueError):
            verify_report(bad, PROBES)


if __name__ == "__main__":
    unittest.main()
