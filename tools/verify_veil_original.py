"""Verify fifteen original hexproof/counter tests; Rust translations remain pending."""
import json
import re
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha
from run_veil_reference_original import XMAGE as HEXPROOF
from run_veil_counter_reference_original import XMAGE as COUNTER


def validate_xml(xml, cls, methods):
    cases = xml.findall('testcase')
    assert len(cases) == int(xml.attrib['tests']) == len(methods)
    assert all(int(xml.attrib[k]) == 0 for k in ('failures', 'errors', 'skipped'))
    assert {c.attrib['name'] for c in cases} == set(methods)
    assert all(c.attrib['classname'] == cls and
               all(c.find(t) is None for t in ('failure', 'error', 'skipped')) for c in cases)


def validate_receipt(receipt, mapping, root=ROOT):
    pin = json.loads((root/'data/reference-engines.json').read_text())['xmage']['revision']
    expected = {'org.mage.test.cards.'+cls.replace('/', '.'): methods for cls, methods in mapping.items()}
    assert receipt['engine'] == 'xmage' and receipt['revision'] == pin and receipt['exit_code'] == 0
    assert receipt['tracked_sources_unchanged'] is True
    assert not receipt['missing_cases'] and not receipt['unexpected_cases'] and receipt['duplicate_cases'] == 0
    assert receipt['expected'] == expected
    source_paths = {'Mage.Tests/src/test/java/'+cls.replace('.', '/')+'.java' for cls in expected}
    assert set(receipt['sources']) == source_paths
    assert sha(root/receipt['license']) == receipt['license_sha256']
    assert len(receipt['reports']) == len(expected) and {r['class'] for r in receipt['reports']} == set(expected)
    for relative, binding in receipt['sources'].items():
        path = root/binding['archive']
        assert sha(path) == binding['archive_sha256'] == binding['original_sha256']
        assert sha(root/'.tmp/references/xmage'/relative) == binding['original_sha256']
        source = path.read_text()
        assert '@Ignore' not in source and '@Disabled' not in source
        methods = re.findall(r'@Test\s+public\s+void\s+(\w+)\s*\(', source)
        cls = relative.removeprefix('Mage.Tests/src/test/java/').removesuffix('.java').replace('/', '.')
        assert len(methods) == len(expected[cls]) and set(methods) == set(expected[cls])
    for report in receipt['reports']:
        assert sha(root/report['path']) == report['sha256']
        cls = report['class']
        validate_xml(ET.parse(root/report['path']).getroot(), cls, expected[cls])
        assert len(report['cases']) == len(expected[cls])
        assert {c['method'] for c in report['cases']} == set(expected[cls])
        assert all(c['status'] == 'passed' for c in report['cases'])


def verify():
    rows = []
    for family, mapping in [('veil', HEXPROOF), ('veil-counter', COUNTER)]:
        base = ROOT/f'artifacts/{family}-reference-original'
        summary = json.loads((base/'summary.json').read_text())
        binding = summary['receipts']['xmage']
        assert sha(ROOT/binding['path']) == binding['sha256']
        receipt = json.loads((ROOT/binding['path']).read_text())
        assert sha(base/'xmage/maven.log') == receipt['log_sha256']
        context = json.loads((base/'xmage/run-context.json').read_text())
        assert all(receipt[k] == v for k, v in context.items())
        assert summary['local_implementation_complete'] is False and summary['full_goal_complete'] is False
        validate_receipt(receipt, mapping)
        for report in receipt['reports']:
            for case in report['cases']:
                rows.append({'class': report['class'], 'method': case['method'], 'original_result': 'passed',
                             'receipt': binding, 'junit': {'path': report['path'], 'sha256': report['sha256']},
                             'rust_translation': 'pending', 'shared_native_comparison': 'pending'})
    assert len(rows) == 15
    return {'scope': __doc__, 'original_tests_passed': 15, 'complete_test_classes': 3, 'cases': rows,
            'new_native_comparison_count': 0, 'whole_card_or_deck_certified': False, 'full_goal_complete': False}


if __name__ == '__main__':
    print(json.dumps(verify(), indent=2))
