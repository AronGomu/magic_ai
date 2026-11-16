"""Reverify saved shared fixtures/views after formatting the fixture builder.

The original collector records its earlier builder hash. Reverify unchanged
recordings and all views using frozen executables, then bind current sources.
"""
import copy
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    prior = ROOT / 'artifacts/graveyard-replacement-shared-local/verification.json'
    original = json.loads(prior.read_text())
    assert original['sources'] == source_hashes()
    builder = 'crates/mtg-runner/tests/common/graveyard_replacements_native.rs'
    changed = [p for p,h in original['guarded'].items() if sha(ROOT/p) != h]
    assert changed == [builder]
    runner = ROOT/'artifacts/graveyard-replacement-verified-binaries/mtg-runner'
    desktop = ROOT/'artifacts/graveyard-replacement-verified-binaries/mtg-desktop'
    count = 0
    for row in original['scenarios']:
        path = ROOT/row['recording']
        assert sha(path) == row['recording_sha256'] and sha(ROOT/row['input']) == row['input_sha256']
        record=json.loads(path.read_text());assert record['case']==json.loads((ROOT/row['input']).read_text())
        subprocess.run([str(runner),'rules-verify',str(path)],cwd=ROOT,capture_output=True,check=True,timeout=180)
        for frame in row['perspectives']:
            stored=ROOT/frame['path'];assert sha(stored)==frame['sha256']
            raw=subprocess.check_output([str(desktop),str(path),'--game','1','--checkpoint',str(frame['checkpoint']),'--player',frame['player']],cwd=ROOT,timeout=180)
            assert raw == stored.read_bytes()
            shown=json.loads(raw);assert shown['verified'] and shown['inspection'] is None
            count += 1
    assert count == 140
    # The Rust test independently regenerates each Case and compares it to the
    # checked-in fixture, then executes, reexecutes and tampers with the recording.
    testlog=ROOT/'artifacts/graveyard-replacement-shared-tests.log'
    assert 'test result: ok. 1 passed; 0 failed' in testlog.read_text()
    result=copy.deepcopy(original)
    result['scope']=__doc__.strip()
    result['original_collection']={'path':str(prior.relative_to(ROOT)),'sha256':sha(prior)}
    result['reverified_frames']=count
    result['changed_builder']={'path':builder,'original_sha256':original['guarded'][builder],'current_sha256':sha(ROOT/builder)}
    paths=[ROOT/p for p in original['guarded']]+[Path(__file__).resolve(),testlog,ROOT/'crates/mtg-runner/tests/graveyard_replacements_native.rs']
    result['guarded']={str(p.relative_to(ROOT)):sha(p) for p in paths}
    assert source_hashes()==result['sources']
    with (ROOT/'artifacts/graveyard-replacement-shared-local-reverified.json').open('x') as f:json.dump(result,f,indent=2);f.write('\n')
    print('Reverified ten recordings and all 140 saved ordinary player views')


if __name__=='__main__':main()
