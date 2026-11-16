"""Verify the preserved pre-implementation Surgical reference evidence.

Forge's three intentional red tests remain failures. This verifies their precise
identity and symptom, rather than treating a nonzero Maven exit as success.
"""
import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
RECEIPT = ROOT / "artifacts/surgical-reference-inspection.json"
EXPECTED_FAILURES = {
    "choosingZeroMayLeaveTheTargetInItsGraveyard": "expected [0] but found [1]",
    "choosingZeroLeavesAllMatchingCopies": "expected [0] but found [2]",
    "choosingHiddenCopiesCanLeaveBothGraveyardCopies": "expected [2] but found [4]",
}
COMMON_CASES = set(EXPECTED_FAILURES) | {"choosingAllExilesEveryMatchingCopy"}
XMAGE_CASES = COMMON_CASES | {
    "ownGraveyardMayBeTargetedAndLeftUnchanged",
    "twoLifeCanPayWithoutBlackMana",
}


def verify(receipt):
    for path, digest in receipt["files"].items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Evidence changed: {path}")
    totals = {"original_passes": 0, "diagnostic_passes": 0, "diagnostic_failures": 0}
    for row in receipt["reports"]:
        root = ET.parse(ROOT / row["path"]).getroot()
        cases = root.findall(".//testcase")
        if len(cases) != row["tests"]:
            raise ValueError(f"Test count differs: {row['path']}")
        if row["kind"] == "diagnostic":
            expected = XMAGE_CASES if row["engine"] == "xmage" else COMMON_CASES
            if len(cases) != len(expected) or {c.attrib["name"] for c in cases} != expected:
                raise ValueError("Missing, duplicate or unexpected diagnostic case")
        for case in cases:
            if case.find("error") is not None or case.find("skipped") is not None:
                raise ValueError(f"Unexpected error or skipped test: {case.attrib['name']}")
            failure = case.find("failure")
            expected_failure = (row["kind"] == "diagnostic" and row["engine"] == "forge"
                                and case.attrib["name"] in EXPECTED_FAILURES)
            if expected_failure:
                message = "" if failure is None else failure.attrib.get("message", "")
                if ("Only selected copies may be exiled" not in message
                        or EXPECTED_FAILURES[case.attrib["name"]] not in message):
                    raise ValueError(f"Changed Forge failure: {case.attrib['name']}")
                totals["diagnostic_failures"] += 1
            elif failure is not None:
                raise ValueError(f"Unexpected failure: {case.attrib['name']}")
            else:
                totals["original_passes" if row["kind"] == "original" else "diagnostic_passes"] += 1
    if totals != {"original_passes": 29, "diagnostic_passes": 7, "diagnostic_failures": 3}:
        raise ValueError(f"Unexpected evidence totals: {totals}")
    return totals


if __name__ == "__main__":
    print(json.dumps(verify(json.loads(RECEIPT.read_text())), sort_keys=True))
