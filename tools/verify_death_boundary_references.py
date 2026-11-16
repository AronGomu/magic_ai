"""Verify five original death/destruction methods without claiming their translation."""
import json
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha
from run_death_boundary_references import XMAGE


def verify(root=ROOT):
    out = root / 'artifacts/death-boundary-reference-original'
    summary = json.loads((out / 'summary.json').read_text())
    binding = summary['receipts']['xmage']
    assert sha(root / binding['path']) == binding['sha256']
    receipt = json.loads((root / binding['path']).read_text())
    pin = json.loads((root / 'data/reference-engines.json').read_text())['xmage']['revision']
    assert receipt['engine'] == 'xmage' and receipt['revision'] == pin
    assert receipt['exit_code'] == 0 and receipt['tracked_sources_unchanged']
    expected = {'org.mage.test.cards.' + k.replace('/', '.'): v for k, v in XMAGE.items()}
    assert receipt['expected'] == expected and len(receipt['reports']) == 2
    assert receipt['missing_cases'] == receipt['unexpected_cases'] == [] and receipt['duplicate_cases'] == 0
    assert sha(out / 'xmage/maven.log') == receipt['log_sha256']
    assert sha(root / receipt['license']) == receipt['license_sha256']
    assert set(receipt['sources']) == {'Mage.Tests/src/test/java/' + c.replace('.', '/') + '.java' for c in expected}
    for row in receipt['sources'].values():
        assert sha(root / row['archive']) == row['archive_sha256'] == row['original_sha256']
    found = set()
    for report in receipt['reports']:
        cls = report['class']
        assert cls in expected and cls not in found
        found.add(cls)
        assert sha(root / report['path']) == report['sha256']
        xml = ET.parse(root / report['path']).getroot()
        assert int(xml.attrib['tests']) == len(expected[cls]) and all(int(xml.attrib[k]) == 0 for k in ('errors', 'failures', 'skipped'))
        cases = xml.findall('testcase')
        names = [c.attrib['name'] for c in cases]
        assert len(names) == len(set(names)) == len(expected[cls]) and set(names) == set(expected[cls])
        assert all(not any(c.find(k) is not None for k in ('error', 'failure', 'skipped')) for c in cases)
        assert report['cases'] == [{'method': n, 'status': 'passed'} for n in names]
    assert found == set(expected)
    return {'xmage': 5, 'forge': 0}


if __name__ == '__main__':
    print(verify())
