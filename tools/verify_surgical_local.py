"""Save verified Surgical recordings and both ordinary replay perspectives.

This is local CLI evidence, not a native-engine comparison or manual UI acceptance.
Use a new directory for each run; existing evidence is never replaced.
"""
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    output = ROOT / 'artifacts/surgical-local-replay'
    output.mkdir(exist_ok=False)
    runner = ROOT / 'target/debug/mtg-runner'
    desktop = ROOT / 'target/debug/mtg-desktop'
    sources = source_hashes()
    binaries = {str(p.relative_to(ROOT)): sha(p) for p in (runner, desktop)}
    script_hash = sha(Path(__file__))
    fixtures = sorted((ROOT / 'fixtures/surgical').glob('*.json'))
    assert len(fixtures) == 9
    inputs = {str(p.relative_to(ROOT)): sha(p) for p in fixtures}
    audit_path = ROOT / 'artifacts/surgical-upgrade-regression/verification.json'
    audit_hash = sha(audit_path)
    audit = json.loads(audit_path.read_text())
    (output / 'run-context.json').write_text(json.dumps({
        'sources': sources, 'binaries': binaries, 'inputs': inputs,
        'script_sha256': script_hash, 'upgrade_audit_sha256': audit_hash,
    }, indent=2) + '\n')

    def run(*args):
        result = subprocess.run(list(map(str, args)), cwd=ROOT, capture_output=True,
                                text=True, timeout=120)
        if result.returncode:
            raise RuntimeError(result.stderr)
        return result.stdout

    def frame(path, destination, *args):
        raw = run(desktop, path, *args)
        value = json.loads(raw)
        assert value['verified'] and value['inspection'] is None
        destination.write_text(raw)
        return value

    rows = []
    frames = searches = 0
    for fixture in fixtures:
        directory = output / fixture.stem
        directory.mkdir()
        recording = directory / 'recording.json'
        run(runner, 'rules-scenario', fixture, recording)
        run(runner, 'rules-verify', recording)
        record = json.loads(recording.read_text())
        assert record['schema'] == 30
        assert record['engine_source_hash'] == audit['engine_source_hash']
        assert record['content_hash'] == audit['content_hashes']['turns']
        for index, checkpoint in enumerate(record['checkpoints']):
            prompt = checkpoint.get('resolution_prompt')
            search = prompt.get('SearchNameAndExile') if isinstance(prompt, dict) else None
            for player_index, (player, cli) in enumerate((('One', 'one'), ('Two', 'two'))):
                rendered = frame(recording, directory / f'{index:02d}-{cli}.frame.json',
                                 '--game', '1', '--checkpoint', index, '--player', cli)
                game = rendered['frame']['content']['Game']
                assert game['observation'] == checkpoint['observations'][player_index]
                assert rendered['frame']['at_end'] == (index == len(record['checkpoints']) - 1)
                if search:
                    assert game['observation'].get('revealed_hand', []) == []
                    if search['actor'] == player:
                        assert game['prompt'] == {'Resolution': prompt}
                    else:
                        assert game['prompt'] is None
                        assert game['next_decision']['action'] is None
                    searches += 1
                frames += 1
        rows.append({'fixture': str(fixture.relative_to(ROOT)), 'fixture_sha256': sha(fixture),
                     'recording': str(recording.relative_to(ROOT)), 'sha256': sha(recording),
                     'checkpoints': len(record['checkpoints'])})
    assert searches == 16  # Eight completed searches, both player perspectives.
    match_path = ROOT / audit['featured_match']['path']
    assert sha(match_path) == audit['featured_match']['sha256']
    initial = frame(match_path, output / 'featured-initial-frame.json', '--frame', 0)
    count = initial['frame']['frame_count']
    final = frame(match_path, output / 'featured-final-frame.json', '--frame', count - 1)
    assert final['frame']['at_end'] and final['frame']['frame_count'] == count
    assert final['frame']['content']['Match']['score'] == json.loads(match_path.read_text())['result']
    assert sources == source_hashes() and script_hash == sha(Path(__file__))
    assert all(sha(ROOT / p) == h for p, h in binaries.items())
    assert all(sha(ROOT / p) == h for p, h in inputs.items())
    assert sha(audit_path) == audit_hash
    report = {'scope': __doc__.strip(), 'sources': sources, 'binaries': binaries,
              'script_sha256': script_hash, 'schema': 30,
              'upgrade_audit': {'path': str(audit_path.relative_to(ROOT)), 'sha256': audit_hash},
              'scenarios': rows, 'diagnostic_frames': frames, 'private_search_frames': searches,
              'featured_frame_count': count,
              'native_qualification_complete': False, 'full_goal_complete': False,
              'files': {str(p.relative_to(ROOT)): sha(p) for p in sorted(output.rglob('*.json'))}}
    (output / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f'Verified {len(rows)} scenarios, {frames} diagnostic frames ({searches} search perspectives), '
          f'and final featured frame {count - 1}/{count}')


if __name__ == '__main__':
    main()
