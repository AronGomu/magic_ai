"""Check the preserved original tests and project-authored Bowmasters probes.

This validates reference evidence, not a local Bowmasters implementation.
"""
import json
import xml.etree.ElementTree as ET

from compare_damage_scenarios import ROOT, sha

PROBES = {
    "entryCreatesAndGrowsArmyBeforeStateActions",
    "upkeepDrawDoesNotConsumeFirstDrawStepExemption",
    "firstDrawStepDrawCountsBeforeBowmastersEnters",
    "eachCardInOneDrawInstructionTriggersSeparately",
    "ownDrawsDoNotTrigger",
    "armyDamagedByTheTriggerGrowsBeforeLethalStateAction",
    "amassChoosesAmongArmiesWithoutTargetingProtection",
    "amassRetainsTheExistingArmyAndAddsOrc",
    "torporOrbSuppressesEntryButNotLaterDrawTriggers",
}
PINS = {"xmage": "688ee53a9a2dc4646bf0588cd900f2ab91ca45e8",
        "forge": "75a77f431f84c32dda05c43a44980acbaef872f0"}


def verify_report(root, expected):
    cases = root.findall(".//testcase")
    names = [case.attrib["name"] for case in cases]
    if len(names) != len(expected) or set(names) != set(expected):
        raise ValueError("Missing, duplicate or unexpected test")
    for case in cases:
        if any(case.find(tag) is not None for tag in ("failure", "error", "skipped")):
            raise ValueError("A required reference test did not pass: " + case.attrib["name"])
    return len(cases)


def checked(path, digest):
    if sha(ROOT / path) != digest:
        raise ValueError("Evidence changed: " + path)


def verify(receipt):
    if receipt["native_pins"] != PINS:
        raise ValueError("Reference revision changed")
    checked(receipt["runtime_baseline"], receipt["runtime_baseline_sha256"])
    for path, digest in receipt["evidence"].items():
        checked(path, digest)
    original = json.loads((ROOT / "artifacts/reference-tests/bowmasters-original-receipt.json").read_text())
    original_count = 0
    for row in original["reports"]:
        checked(row["report"], row["report_sha256"])
        if "source" in row:
            checked(row["source"], row["source_sha256"])
        for path, digest in row.get("sources", {}).items():
            checked(path, digest)
        count = verify_report(ET.parse(ROOT / row["report"]).getroot(), row["methods"])
        if count != row["tests"]:
            raise ValueError("Original test count changed")
        original_count += count
    for path, digest in original["logs"].items():
        checked(path, digest)
    probes = verify_report(ET.parse(ROOT / "artifacts/reference-tests/TEST-bowmasters-boundary.xml").getroot(), PROBES)
    if set(receipt["probe_methods"]) != PROBES or len(receipt["probe_methods"]) != len(PROBES):
        raise ValueError("Probe list changed")
    if (original_count != original["tests_passed"] or original_count != receipt["original_tests_passed"]
            or probes != receipt["project_authored_xmage_probes_passed"] or (original_count, probes) != (20, 9)):
        raise ValueError("Unexpected reference totals")
    archive = ROOT / receipt["failed_attempt"]
    for name, digest in json.loads(archive.read_text()).items():
        if sha(archive.parent / name) != digest:
            raise ValueError("Failed adapter attempt changed")
    return {"original_passes": original_count, "project_authored_xmage_passes": probes}


if __name__ == "__main__":
    receipt = json.loads((ROOT / "artifacts/bowmasters-reference-inspection.json").read_text())
    print(json.dumps(verify(receipt), sort_keys=True))
