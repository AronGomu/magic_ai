"""Verify the paired recordings with the headless runner and desktop readers."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

from audit import SEATS, WINDOWS, read, write


def verify(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True, timeout=30)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def replay(path):
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        checkpoints = read(path)['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for player, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                decoded = json.loads(raw)
                assert decoded['verified'] and decoded['inspection'] is None
                frame = decoded['frame']['content']['Game']
                own, other = (checkpoint['observations'][n] for n in (player, 1 - player))
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own['mana_values']
                for key in ('previous_decision', 'next_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                frames.append({'index': index, 'seat': seat, 'sha256': sha256(raw).hexdigest()})
        raw = checked('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.stem, frames

    windows = read(WINDOWS)
    stock_names = {row['name'] for row in windows if not row.get('companions')}
    stock_names.update(('bot', 'marked-damage-and-replacement'))
    companion_names = {row['name'] for row in windows if row.get('companions')}
    paths = sorted((run / 'recordings').glob('*.json'))
    companions = sorted((run / 'companions').glob('*.json'))
    assert {p.stem for p in paths} == {f'{name}-{seat}' for name in stock_names for seat in SEATS}
    assert {p.stem for p in companions} == {f'{name}-{seat}' for name in companion_names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = dict(workers.map(replay, paths))

    sample = (run / 'recordings' / 'stack-and-restore-One.json').read_bytes()
    wrong_payment = json.loads(sample)
    casts = [step['action']['PayWithManaAbilities']['action'] for step in wrong_payment['case']['decisions']
             if isinstance(step['action'], dict) and 'PayWithManaAbilities' in step['action']]
    assert casts[0]['CastSpell']['payment'] == [0, 0, 1, 0, 0, 0]
    casts[0]['CastSpell']['payment'] = [1, 0, 0, 0, 0, 0]
    wrong_target = json.loads(sample)
    first, second = [step['action']['PayWithManaAbilities']['action']['Cast']['target']
                     for step in wrong_target['case']['decisions'] if isinstance(step['action'], dict)
                     and 'Cast' in step['action'].get('PayWithManaAbilities', {}).get('action', {})]
    assert first != second
    second['Object'] = first['Object']
    wrong_observation = json.loads(sample)
    sentry, = (c for c in wrong_observation['checkpoints'][-1]['observations'][1]['characteristics'].values()
               if c['name'] == "Dragon's Eye Sentry")
    assert sentry['stats'] == [1, 3]
    sentry['stats'] = [0, 2]

    rejected = []
    for name, record in [('wrong-black-payment', wrong_payment), ('stale-source-target', wrong_target),
                         ('wrong-second-seat-restored-stats', wrong_observation)]:
        path = output / f'{name}.json'
        write(path, record)
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{name}-{program}.log').write_bytes(result.stderr)
        rejected.append(name)

    sample = json.loads(sample)
    summary = {
        'engine_source_hash': sample['engine_source_hash'],
        'stock_definitions_content_hash': sample['content_hash'],
        'runner_recordings_verified': len(verified),
        'runner_checkpoints_verified': sum(len(frames) // 2 for frames in verified.values()),
        'desktop_perspectives_verified': sum(map(len, verified.values())),
        'desktop_inspections_verified': len(verified),
        'companion_recordings_verified_in_process': len(companions),
        'companion_checkpoints_verified_in_process': sum(len(read(path)['checkpoints']) for path in companions),
        'companion_definitions_content_hashes': sorted({read(path)['content_hash'] for path in companions}),
        'tampered_payloads_rejected_by_both_readers': rejected,
    }
    write(output / 'frames.json', verified)
    write(output / 'summary.json', summary)
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('run', type=Path)
    cli.add_argument('binaries', type=Path)
    args = cli.parse_args()
    verify(args.run, args.binaries.resolve())
