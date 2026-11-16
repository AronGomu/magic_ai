"""Verify the preserved original XMage test run; this is not a Rust/native comparison."""
import json
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha

METHODS = {'test_FromBattlefield', 'test_FromStack', 'test_MakeSureNoTriggerInWrongZones'}
CLASS = 'org.mage.test.cards.single.mh2.DauthiVoidwalkerTest'


def verify(root=ROOT):
    base = root / 'artifacts/dauthi-reference-original'
    summary = json.loads((base / 'summary.json').read_text())
    receipt_path = root / summary['receipts']['xmage']['path']
    assert sha(receipt_path) == summary['receipts']['xmage']['sha256']
    r = json.loads(receipt_path.read_text())
    assert r['engine'] == 'xmage' and r['revision'] == '688ee53a9a2dc4646bf0588cd900f2ab91ca45e8'
    assert r['exit_code'] == 0 and r['tracked_sources_unchanged'] is True
    assert not r['missing_cases'] and not r['unexpected_cases'] and r['duplicate_cases'] == 0
    assert r['expected'] == {CLASS: sorted(METHODS)}
    assert sha(base / 'xmage/maven.log') == r['log_sha256']
    assert sha(root / r['license']) == r['license_sha256']
    for source in r['sources'].values():
        assert sha(root / source['archive']) == source['archive_sha256'] == source['original_sha256']
    assert len(r['reports']) == 1
    report = r['reports'][0]
    assert report['class'] == CLASS and sha(root / report['path']) == report['sha256']
    xml = ET.parse(root / report['path']).getroot()
    cases = xml.findall('testcase')
    assert len(cases) == int(xml.attrib['tests']) == 3
    assert {c.attrib['name'] for c in cases} == METHODS
    assert all(c.attrib['classname'] == CLASS and not list(c.findall('failure') + c.findall('error') + c.findall('skipped')) for c in cases)
    assert {c['method'] for c in report['cases']} == METHODS
    assert len(report['cases']) == 3 and all(c['status'] == 'passed' for c in report['cases'])
    return {'original_xmage_tests_passed': 3, 'native_comparison_complete': False}


if __name__ == '__main__':
    print(json.dumps(verify(), indent=2))
