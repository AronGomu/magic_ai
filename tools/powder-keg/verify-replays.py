"""Verify the stock recordings and both public replay perspectives."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess

from audit import SEATS, WINDOWS, read


def verify(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], capture_output=True)

    def checked(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def recording(path):
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        checkpoints = read(path)['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for number, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][number], checkpoint['observations'][1 - number]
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
        return path.name, frames

    paths = sorted((run / 'recordings').glob('*.json'))
    assert {p.stem for p in paths} == {f"{w['name']}-{s}" for w in read(WINDOWS) for s in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        verified = dict(workers.map(recording, paths))

    sample = run / 'recordings' / 'decline-second-fuse-One.json'
    wrong_choice = read(sample)
    choices = [row['action']['Resolve']['choice']['PutCountersOnSource']
               for row in wrong_choice['case']['decisions']
               if isinstance(row['action'], dict) and 'Resolve' in row['action']]
    assert choices == [{'put': True}, {'put': False}]
    choices[1]['put'] = True
    wrong_sacrifice = read(sample)
    activation, = (row['action']['ActivateSacrifice'] for row in wrong_sacrifice['case']['decisions']
                   if isinstance(row['action'], dict) and 'ActivateSacrifice' in row['action'])
    assert activation['source'] == activation['sacrifice']
    activation['sacrifice'] = 2  # One of the Islands in the setup.
    wrong_lki = read(sample)
    counter_sweep = 'DestroyArtifactsAndCreaturesWithManaValueEqualToSourceCounters'
    for checkpoint in wrong_lki['checkpoints']:
        for spell in checkpoint['observations'][1]['stack']:
            kind = spell['kind']
            if not isinstance(kind, dict):
                continue
            instructions = kind.get('Ability', {}).get('instructions', [])
            if instructions and counter_sweep in instructions[0]:
                lki = instructions[0][counter_sweep]
                assert lki == {'counter': 'Fuse', 'last_known': 1}
                lki['last_known'] = 0
    assert wrong_lki != read(sample)
    rejects = {'changed-fuse-choice': wrong_choice, 'incorrect-sacrifice': wrong_sacrifice,
               'altered-source-counter-lki': wrong_lki}
    for name, altered in rejects.items():
        path = output / f'{name}.json'
        path.write_text(json.dumps(altered, separators=(',', ':')) + '\n')
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{name}-{program}.log').write_bytes(result.stderr)

    sample = read(sample)
    summary = {
        'engine_source_hash': sample['engine_source_hash'],
        'stock_definitions_content_hash': sample['content_hash'],
        'runner_recordings_verified': len(verified),
        'runner_checkpoints_verified': sum(len(frames) // 2 for frames in verified.values()),
        'desktop_perspectives_verified': sum(map(len, verified.values())),
        'desktop_inspections_verified': len(verified),
        'tampered_payloads_rejected_by_both_readers': list(rejects),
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
