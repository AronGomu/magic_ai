"""Verify every stock-catalogue checkpoint from both seats in the headless CLIs."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys


def verify(run):
    binaries = run / 'target' / 'debug'
    output = run / 'cli'
    output.mkdir(exist_ok=False)
    paths = sorted((run / 'recordings').glob('*.json'))
    assert paths

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def frames(path):
        checked('mtg-runner', 'rules-verify', path)
        record = json.loads(path.read_bytes())
        checkpoints = record['checkpoints']
        verified = []
        for index, checkpoint in enumerate(checkpoints):
            for number, seat in enumerate(('One', 'Two')):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][number], checkpoint['observations'][1 - number]
                assert frame['observation'] == own
                assert all(str(card['id']) not in own['characteristics'] for card in other['state']['own_hand'])
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for key in ('next_decision', 'previous_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                verified.append({
                    'recording': path.name, 'frame': index, 'seat': seat, 'sha256': sha256(raw).hexdigest(),
                })
        raw = checked('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return verified

    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = [frame for per_record in workers.map(frames, paths) for frame in per_record]

    wrong_x = json.loads((run / 'recordings' / 'temporal-One.json').read_bytes())
    cast, = (row['action']['PayWithManaAbilities']['action']['CastSpellWithX']
             for row in wrong_x['case']['decisions']
             if isinstance(row['action'], dict)
             and 'CastSpellWithX' in row['action'].get('PayWithManaAbilities', {}).get('action', {}))
    cast['x'] += 1
    wrong_view = json.loads((run / 'recordings' / 'temporal-One.json').read_bytes())
    wrong_view['checkpoints'][-1]['observations'][1]['state']['life'][0] += 1

    rejections = 0
    for name, record in [('changed-x', wrong_x),
                         ('other-seat-observation', wrong_view)]:
        path = output / f'{name}.json'
        path.write_text(json.dumps(record, separators=(',', ':')) + '\n')
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{name}-{program}.log').write_bytes(result.stderr)
            rejections += 1

    summary = {
        'runner_recordings_verified': len(paths),
        'desktop_perspectives_verified': len(verified),
        'inspections_verified': len(paths),
        'tampered_payloads_rejected': rejections,
    }
    (output / 'frames.json').write_text(json.dumps(verified, indent=2) + '\n')
    (output / 'summary.json').write_text(json.dumps(summary, sort_keys=True, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
