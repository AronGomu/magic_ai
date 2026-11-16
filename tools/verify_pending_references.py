"""Verify original executions for pending mill-watcher, radiation and Zulaport translations."""
import json
import re
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha

PREFIX = 'org.mage.test.cards.'
GROUPS = {
    'supplier': {
        'single.pip.GlowingOneTest': ['test_MillSelf', 'test_MillOpponent'],
        'single.pip.InfestingRadroachTest': ['test_MillSelf', 'test_MillOpponent']},
    'death-boundary': {
        'triggers.dies.ZulaportCutthroatTest': ['testDiesAndControllerDamage', 'testTriggersWhenDevoured'],
        'single.shm.FracturingGustTest': ['testWithStaticAbility', 'testWithTriggerdAbility', 'testWithIndestructible']},
    'mill-combat': {'single.pip.InfestingRadroachTest': ['test_Damage']},
}


def verify():
    pending = []
    evidence = {}
    pin = json.loads((ROOT / 'data/reference-engines.json').read_text())['xmage']['revision']
    observed_by_class = {}
    for family, methods in GROUPS.items():
        base = ROOT / f'artifacts/{family}-reference-original'
        summary = json.loads((base / 'summary.json').read_text())
        evidence[str((base / 'summary.json').relative_to(ROOT))] = sha(base / 'summary.json')
        binding = summary['receipts']['xmage']
        path = ROOT / binding['path']
        assert sha(path) == binding['sha256']
        evidence[binding['path']] = binding['sha256']
        receipt = json.loads(path.read_text())
        assert receipt['engine'] == 'xmage' and receipt['revision'] == pin and receipt['exit_code'] == 0
        assert receipt['tracked_sources_unchanged'] and not receipt['missing_cases'] and not receipt['unexpected_cases'] and receipt['duplicate_cases'] == 0
        expected = {PREFIX + cls: set(names) for cls, names in methods.items()}
        assert {cls: set(names) for cls, names in receipt['expected'].items()} == expected
        for p, digest in [(path.parent / 'maven.log', receipt['log_sha256']),
                          (ROOT / receipt['license'], receipt['license_sha256'])]:
            assert sha(p) == digest
            evidence[str(p.relative_to(ROOT))] = digest
        for relative, source in receipt['sources'].items():
            assert sha(ROOT / source['archive']) == source['archive_sha256'] == source['original_sha256']
            assert sha(ROOT / '.tmp/references/xmage' / relative) == source['original_sha256']
            evidence[source['archive']] = source['archive_sha256']
        assert len(receipt['reports']) == len(expected)
        assert {r['class'] for r in receipt['reports']} == set(expected)
        for report in receipt['reports']:
            xml_path = ROOT / report['path']
            assert sha(xml_path) == report['sha256']
            evidence[report['path']] = report['sha256']
            xml = ET.parse(xml_path).getroot(); cases = xml.findall('testcase')
            cls = report['class']
            assert len(cases) == int(xml.attrib['tests']) == len(expected[cls])
            assert all(int(xml.attrib[k]) == 0 for k in ('failures', 'errors', 'skipped'))
            assert {c.attrib['name'] for c in cases} == expected[cls]
            assert all(c.attrib['classname'] == cls and all(c.find(t) is None for t in ('failure', 'error', 'skipped')) for c in cases)
            assert len(report['cases']) == len(expected[cls]) and {c['method'] for c in report['cases']} == expected[cls]
            assert all(c['status'] == 'passed' for c in report['cases'])
            if 'FracturingGustTest' in cls:
                continue
            observed_by_class.setdefault(cls, set()).update(expected[cls])
            for method in sorted(expected[cls]):
                pending.append({'class': cls, 'method': method, 'original_result': 'passed',
                                'receipt': binding, 'junit': {'path': report['path'], 'sha256': report['sha256']},
                                'rust_translation': 'pending', 'shared_native_comparison': 'pending'})
    assert len(pending) == 7
    # Inventory every @Test method in these three complete tracked source files.
    for cls, methods in observed_by_class.items():
        source = ROOT / '.tmp/references/xmage/Mage.Tests/src/test/java' / (cls.replace('.', '/') + '.java')
        text = source.read_text()
        assert '@Ignore' not in text and '@Disabled' not in text
        declared = re.findall(r'@Test\s+public\s+void\s+(\w+)\s*\(', text)
        assert set(declared) == methods and len(declared) == len(methods)
    return {'scope': __doc__, 'xmage_revision': pin, 'pending_cases': pending, 'evidence': evidence,
            'original_tests_passed': 7, 'new_original_test_executions': 1,
            'new_native_comparison_count': 0, 'full_goal_complete': False}


if __name__ == '__main__':
    print(json.dumps(verify(), indent=2))
