"""Check paired Lantern recordings with the headless replay and development CLIs."""
import argparse
from collections import Counter
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import subprocess


def unwrap(action):
    if isinstance(action, dict) and 'PayWithManaAbilities' in action:
        return action['PayWithManaAbilities']['action']
    return action


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + '\n')


def verify(recordings, binaries, output):
    output.mkdir()

    def run(program, *args):
        return subprocess.run([binaries / program, *map(str, args)], text=True, capture_output=True)

    replays = sorted(recordings.glob('*.json'))
    assert len(replays) == 28
    summary = Counter()
    frames = []
    for path in replays:
        record = json.loads(path.read_bytes())
        runner = run('mtg-runner', 'rules-verify', path)
        assert runner.returncode == 0, runner.stderr
        summary['rules_verified'] += 1
        checkpoints = record['checkpoints']
        indices = {0, len(checkpoints) - 1}
        for offset, decision in enumerate(record['case']['decisions']):
            action = unwrap(decision['action'])
            if isinstance(action, dict) and {
                    'CastSpell', 'ChooseTriggerTarget', 'ActivateSacrificeOption'} & action.keys():
                indices.update((offset, offset + 1))
        for index in sorted(indices):
            for seat_index, seat in enumerate(('One', 'Two')):
                result = run('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                assert result.returncode == 0, result.stderr
                document = json.loads(result.stdout)
                assert document['verified'] and document['inspection'] is None
                game = document['frame']['content']['Game']
                view = game['observation']
                assert view == checkpoints[index]['observations'][seat_index]
                if game['decision_actor'] != seat:
                    assert game['prompt'] is None
                for direction in ('next_decision', 'previous_decision'):
                    decision = game[direction]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                other_view = checkpoints[index]['observations'][1 - seat_index]
                for card in other_view['state']['own_hand']:
                    assert str(card['id']) not in view['characteristics']
                if index == 0:
                    for number, obj in enumerate(record['case']['setup']['objects'], 1):
                        if obj['zone'] == 'Library':
                            assert str(number) not in view['characteristics']
                frames.append({'recording': path.name, 'frame': index, 'seat': seat,
                               'sha256': sha256(result.stdout.encode()).hexdigest()})
                summary['desktop_perspectives_verified'] += 1
        inspection = run('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert inspection.returncode == 0, inspection.stderr
        assert json.loads(inspection.stdout)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        summary['inspections_verified'] += 1

    valid = json.loads((recordings / 'own-entry-draw-One.json').read_bytes())
    for label, action_name, field, value in [
        ('wrong-option', 'ActivateSacrificeOption', 'ability', 2),
        ('missing-payment', 'ActivateSacrificeOption', 'payment', [0] * 6),
        ('no-target', 'ChooseTriggerTarget', 'target', None),
    ]:
        tampered = deepcopy(valid)
        actions = (unwrap(d['action']) for d in tampered['case']['decisions'])
        choice = next(a[action_name] for a in actions if isinstance(a, dict) and action_name in a)
        choice[field] = value
        path = output / f'{label}.json'
        write_json(path, tampered)
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path, '--inspect'))]:
            result = run(program, *args)
            assert result.returncode != 0
            (output / f'{label}-{program}.log').write_text(result.stderr)
            summary['tampered_payloads_rejected'] += 1

    pool = json.loads(Path('data/selected-pool/frozen/pool.json').read_bytes())
    variant = '8c5e3cb1c44bd391da300bb8ce6e476d27f0b7263b566ef2a8b98d071416d734'

    def registered_name(identity):
        row = pool['matrix'][identity]
        return row['faces'][0]['name'] if row['oracle_definition']['layout'] == 'transform' else row['name']

    deck = {}
    for zone in ('main', 'sideboard'):
        entries = pool['variants'][variant][zone]
        deck[zone] = {registered_name(card): copies for card, copies in entries.items()}
        assert len(deck[zone]) == len(entries)
    config = json.loads(Path('fixtures/matches/forest-creatures.json').read_bytes())
    config['setup']['decks'] = [deck, deck]
    config['plans'] = [{'play_first': True, 'rules': []}, {'play_first': False, 'rules': []}]
    path = output / 'frozen-variant-development.json'
    write_json(path, config)
    worker = run('mtg-desktop', '--check-development', path)
    (output / 'frozen-variant-development.log').write_text(worker.stdout + worker.stderr)
    if worker.returncode:
        assert 'Blood Moon' in worker.stderr and 'Soul-Guide Lantern' not in worker.stderr, worker.stderr
    summary['joint_variant_worker_admitted'] = worker.returncode == 0
    write_json(output / 'frames.json', frames)
    write_json(output / 'summary.json', summary)
    print(json.dumps(summary, sort_keys=True))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('recordings', 'binaries', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    verify(args.recordings, args.binaries, args.output)
