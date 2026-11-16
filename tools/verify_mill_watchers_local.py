"""Reexecute Mill watcher fixtures and verify both ordinary replay perspectives.

Local player/replay evidence, not native-engine or manual GUI acceptance.
"""
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / 'artifacts/mill-watchers-views'
    out.mkdir(exist_ok=False)
    binaries = ROOT / 'artifacts/mill-watchers-verified-binaries'
    runner, desktop = binaries / 'mtg-runner', binaries / 'mtg-desktop'
    fixtures = sorted((ROOT / 'fixtures/mill-watchers').glob('*.json'))
    assert len(fixtures) == 8
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in [runner, desktop, binaries / 'mill_watchers_content_hashes', Path(__file__).resolve(), ROOT / 'crates/mtg-runner/tests/common/mill_watchers.rs', *fixtures]}
    sources = source_hashes()
    hashes = json.loads(subprocess.check_output([str(binaries / 'mill_watchers_content_hashes')], cwd=ROOT))
    context = {'guarded': guarded, 'sources': sources, 'hashes': hashes}
    (out / 'run-context.json').write_text(json.dumps(context, indent=2) + '\n')
    rows = []
    frames = replacements = 0
    for fixture in fixtures:
        directory = out / fixture.stem
        directory.mkdir()
        record_path = directory / 'recording.json'
        for args, label in [(['rules-scenario', fixture, record_path], 'execute'),
                            (['rules-verify', record_path], 'verify'),
                            (['rules-scenario', fixture, directory / 'repeat.json'], 'repeat')]:
            result = subprocess.run([str(runner), *map(str, args)], cwd=ROOT, capture_output=True, timeout=180)
            with (directory / (label + '.log')).open('xb') as f: f.write(result.stdout + result.stderr)
            result.check_returncode()
        assert record_path.read_bytes() == (directory / 'repeat.json').read_bytes()
        record = json.loads(record_path.read_text())
        assert record['schema'] == 39 and record['engine_source_hash'] == hashes['engine'] and record['content_hash'] == hashes['turns']
        perspectives = []
        for index, cp in enumerate(record['checkpoints']):
            for seat, cli in enumerate(('one', 'two')):
                raw = subprocess.check_output([str(desktop), str(record_path), '--game', '1', '--checkpoint', str(index), '--player', cli], cwd=ROOT, timeout=180)
                frame = json.loads(raw)
                assert frame['verified'] and frame['inspection'] is None
                shown = frame['frame']['content']['Game']
                assert shown['observation'] == cp['observations'][seat]
                if cp.get('replacement_prompt'):
                    prompt = cp['replacement_prompt']
                    replacements += 1
                    assert shown['decision_actor'] == prompt['actor']
                    if prompt['actor'] == ('One', 'Two')[seat]:
                        assert shown['prompt'] == {'Replacement': prompt}
                    else:
                        assert shown['prompt'] is None and shown['next_decision']['action'] is None
                resolution = cp.get('resolution_prompt')
                if resolution and 'ReturnSourceToHand' in resolution:
                    actor = resolution['ReturnSourceToHand']['actor']
                    if actor == ('One', 'Two')[seat]:
                        assert shown['prompt'] == {'Resolution': resolution}
                    else:
                        assert shown['prompt'] is None and shown['next_decision']['action'] is None
                path = directory / f'{index:03}-{cli}.json'
                with path.open('xb') as f: f.write(raw)
                perspectives.append({'checkpoint': index, 'player': cli, 'path': str(path.relative_to(ROOT)), 'sha256': sha(path)})
                frames += 1
        rows.append({'scenario': fixture.stem, 'input': str(fixture.relative_to(ROOT)), 'input_sha256': sha(fixture),
                     'recording': str(record_path.relative_to(ROOT)), 'recording_sha256': sha(record_path),
                     'checkpoints': len(record['checkpoints']), 'perspectives': perspectives})
    assert frames == sum(2 * r['checkpoints'] for r in rows) and replacements == 0
    assert source_hashes() == sources and all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {**context, 'scope': __doc__.strip(), 'scenarios': rows, 'frames': frames,
              'replacement_choice_perspectives': replacements, 'native_comparison_complete': False,
              'manual_gui_acceptance': False, 'full_goal_complete': False}
    (out / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f'Verified {len(rows)} local scenarios and {frames} ordinary perspectives')


if __name__ == '__main__':
    main()
