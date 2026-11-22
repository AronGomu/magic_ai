"""Use both stock replay readers and check privacy and strict rejection."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

from audit import CARD, SEATS, WINDOWS, read


def verify(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True, timeout=60)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def verify_recording(path):
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        checkpoints = json.loads(path.read_bytes())['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for number, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][number], checkpoint['observations'][1 - number]
                assert frame['observation'] == own
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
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

    names = {window['name'] for window in read(WINDOWS)} | {
        'bot', 'copy-and-ability-loss', 'Counterspell', 'Stifle', 'Lightning Bolt',
    }
    paths = sorted((run / 'recordings').glob('*.json'))
    assert {path.stem for path in paths} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = dict(workers.map(verify_recording, paths))

    sample = (run / 'recordings' / 'cross-fourteen-short-library-One.json').read_bytes()
    wrong_payment = json.loads(sample)
    cast = wrong_payment['case']['decisions'][0]['action']['PayWithManaAbilities']['action']['CastCreature']
    assert cast['payment'] == [0, 0, 1, 0, 0, 0]
    cast['payment'] = [0, 1, 0, 0, 0, 0]
    wrong_observation = json.loads(sample)
    card, = (characteristics for characteristics in
             wrong_observation['checkpoints'][-1]['observations'][1]['characteristics'].values()
             if characteristics['name'] == CARD and characteristics['zone'] == 'Battlefield')
    assert card['stats'] == [5, 2]
    card['stats'][0] = 3

    rejected = []
    for name, record in [('wrong-payment', wrong_payment), ('wrong-second-seat-power', wrong_observation)]:
        path = output / f'{name}.json'
        path.write_text(json.dumps(record, separators=(',', ':')) + '\n')
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{name}-{program}.log').write_bytes(result.stderr)
        rejected.append(name)

    record = json.loads(sample)
    summary = {
        'engine_source_hash': record['engine_source_hash'],
        'stock_definitions_content_hash': record['content_hash'],
        'runner_recordings_verified': len(verified),
        'runner_checkpoints_verified': sum(len(frames) // 2 for frames in verified.values()),
        'desktop_perspectives_verified': sum(map(len, verified.values())),
        'desktop_inspections_verified': len(verified),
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
