import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import xml.etree.ElementTree as ET

import verify_surgical_reference as evidence


class SurgicalReferenceEvidenceTests(unittest.TestCase):
    def test_preserved_native_results(self):
        self.assertEqual(evidence.verify(json.loads(evidence.RECEIPT.read_text())), {
            "original_passes": 29, "diagnostic_passes": 7, "diagnostic_failures": 3,
        })

    def check_changed_report(self, mutate, message):
        receipt = copy.deepcopy(json.loads(evidence.RECEIPT.read_text()))
        row = next(r for r in receipt["reports"]
                   if r["kind"] == "diagnostic" and r["engine"] == "forge")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for report in receipt["reports"]:
                target = root / report["path"]
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((evidence.ROOT / report["path"]).read_bytes())
            path = root / row["path"]
            tree = ET.parse(path)
            mutate(tree.getroot())
            tree.write(path)
            # Rehash the modified XML to test semantic validation independently
            # from the earlier byte-integrity guard.
            receipt["files"] = {
                r["path"]: hashlib.sha256((root / r["path"]).read_bytes()).hexdigest()
                for r in receipt["reports"]
            }
            with patch.object(evidence, "ROOT", root):
                with self.assertRaisesRegex(ValueError, message):
                    evidence.verify(receipt)

    def test_unrelated_failure_is_not_the_known_discrepancy(self):
        def mutate(root):
            root.find(".//failure").set("message", "Initialization failed")
        self.check_changed_report(mutate, "Changed Forge failure")

    def test_reference_fix_requires_rebaseline(self):
        def mutate(root):
            case = next(c for c in root.findall(".//testcase") if c.find("failure") is not None)
            case.remove(case.find("failure"))
        self.check_changed_report(mutate, "Changed Forge failure")

    def test_skipped_control_cannot_count_as_pass(self):
        def mutate(root):
            case = next(c for c in root.findall(".//testcase")
                        if c.attrib["name"] == "choosingAllExilesEveryMatchingCopy")
            ET.SubElement(case, "skipped")
        self.check_changed_report(mutate, "Unexpected error or skipped test")

    def test_missing_case_is_rejected(self):
        def mutate(root):
            root.remove(root.find("testcase"))
        self.check_changed_report(mutate, "Test count differs")


if __name__ == "__main__":
    unittest.main()
