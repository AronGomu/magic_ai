"""Verify the bounded Dauthi chooser diagnostic without claiming GUI coverage."""
import json
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha


def verify_probe(root=ROOT):
    base = root / 'artifacts/dauthi-choice-probe/xmage/first'
    receipt = json.loads((base / 'receipt.json').read_text())
    context = json.loads((base / 'run-context.json').read_text())
    assert all(receipt[k] == v for k, v in context.items())
    assert receipt['engine'] == 'xmage' and receipt['exit_code'] == 0
    assert receipt['revision'] == json.loads((root / 'data/reference-engines.json').read_text())['xmage']['revision']
    adapter = root / 'tools/adapters/xmage/MagicAiDauthiChoiceProbeTest.java'
    assert receipt['adapter_sha256'] == sha(adapter) == sha(base / adapter.name)
    assert receipt['log_sha256'] == sha(base / 'maven.log')
    assert receipt['report_sha256'] == sha(base / 'junit.xml')
    assert receipt['junit'] == dict(tests=2, failures=0, errors=0, skipped=0)
    xml = ET.parse(base / 'junit.xml').getroot()
    assert {k: int(xml.attrib[k]) for k in receipt['junit']} == receipt['junit']
    cases = xml.findall('testcase')
    expected = ['nativeChoiceBoundary[skip=false]', 'nativeChoiceBoundary[skip=true]']
    assert sorted(c.attrib['name'] for c in cases) == expected
    assert sorted(receipt['executed_tests']) == expected == sorted(receipt['expected_tests'])
    assert all(c.find(t) is None for c in cases for t in ('error', 'failure', 'skipped'))
    assert set(receipt['results']) == {'choose.json', 'skip.json'}
    for skip, name in ((False, 'choose.json'), (True, 'skip.json')):
        path = base / 'results' / name
        assert sha(path) == receipt['results'][name]
        assert json.loads(path.read_text()) == {
            'choice': {'minimum': 0, 'maximum': 1, 'candidate_count': 1,
                       'candidate_void_counters': 1, 'native_choice_returned': not skip,
                       'selected_count': 0 if skip else 1, 'skip_requested': skip},
            'after_resolution': {'stack_size': 0, 'source_in_graveyard': True,
                                 'void_counters': 1, 'permission_granted': not skip}}
    return receipt


def verify_rust_rejection(root=ROOT):
    base = root / 'artifacts/dauthi-choice-probe/rust/second'
    receipt = json.loads((base / 'receipt.json').read_text())
    runner = root / 'artifacts/dauthi-verified-binaries/mtg-runner'
    original = root / 'fixtures/dauthi/dauthiBattlefield.json'
    assert receipt['runner_sha256'] == sha(runner)
    assert receipt['original_fixture_sha256'] == sha(original)
    assert receipt['input_sha256'] == sha(base / 'skip.json')
    assert receipt['log_sha256'] == sha(base / 'runner.log')
    assert receipt['exit_code'] == 1 and receipt['output_exists'] is False
    assert not (base / 'recording.json').exists()
    assert (base / 'runner.log').read_text().strip() == 'decision 7: a turn-based decision is required before priority actions'
    expected = json.loads(original.read_text())
    expected['name'] = 'dauthiSkipChoice'
    expected['decisions'] = expected['decisions'][:8]
    expected['decisions'][7]['action'] = 'Pass'
    expected['assertions'] = expected['assertions'][:1]
    assert json.loads((base / 'skip.json').read_text()) == expected
    return receipt


if __name__ == '__main__':
    verify_probe()
    verify_rust_rejection()
    print('Verified native choose/skip pair and Rust pending-choice rejection')
