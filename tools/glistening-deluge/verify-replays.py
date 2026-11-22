"""Verify the stock recordings and both seat perspectives in the headless CLIs."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

SEATS = ('One', 'Two')


def verify(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def verify_recording(path):
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        record = json.loads(path.read_bytes())
        checkpoints = record['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for number, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][number], checkpoint['observations'][1 - number]
                assert frame['observation'] == own
                assert all(str(card['id']) not in own['characteristics'] for card in other['state']['own_hand'])
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for key in ('previous_decision', 'next_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                frames.append({'index': index, 'seat': seat, 'sha256': sha256(raw).hexdigest()})
        raw = checked('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, frames

    inputs = Path(__file__).resolve().parents[2] / 'fixtures/glistening-deluge/windows.json'
    names = {row['name'] for row in json.loads(inputs.read_bytes())}
    companion_cases = {'mixed-colors', 'painted', 'unpainted', 'late-changes'}
    paths = sorted((run / 'recordings').glob('*.json'))
    assert {path.stem for path in paths} == {
        f'{name}-{seat}' for name in (names - companion_cases) | {'bot'} for seat in SEATS
    }
    companions = sorted((run / 'companions').glob('*.json'))
    assert {path.stem for path in companions} == {
        f'{name}-{seat}' for name in companion_cases for seat in SEATS
    }
    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = dict(workers.map(verify_recording, paths))

    sample = (run / 'recordings' / 'temporal-One.json').read_bytes()
    wrong_payment = json.loads(sample)
    cast, = (row['action']['PayWithManaAbilities']['action']['CastSpell']
             for row in wrong_payment['case']['decisions']
             if isinstance(row['action'], dict)
             and row['action'].get('PayWithManaAbilities', {}).get('action', {})
                .get('CastSpell', {}).get('spell') == 1)
    cast['payment'][2] = 1
    wrong_observation = json.loads(sample)
    wrong_observation['checkpoints'][-1]['observations'][1]['state']['life'][0] += 1

    rejected = []
    for name, record in [('wrong-payment', wrong_payment), ('wrong-second-seat-observation', wrong_observation)]:
        path = output / f'{name}.json'
        path.write_text(json.dumps(record, separators=(',', ':')) + '\n')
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
        'companion_checkpoints_verified_in_process': sum(
            len(json.loads(path.read_bytes())['checkpoints']) for path in companions),
        'tampered_payloads_rejected_by_both_readers': rejected,
    }
    (output / 'frames.json').write_text(json.dumps(verified, indent=2) + '\n')
    (output / 'summary.json').write_text(json.dumps(summary, sort_keys=True, indent=2) + '\n')
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('run', type=Path)
    cli.add_argument('binaries', type=Path)
    args = cli.parse_args()
    verify(args.run, args.binaries.resolve())
