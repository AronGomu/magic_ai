#!/usr/bin/env python3
"""Development integration trials for the exact featured Izzet main deck.

These games are not match play, a statistical benchmark, or deck certification.
Every successful seeded trajectory is checked against an explicit-outcome replay
by the Rust runner. Gzip archives retain complete canonical recordings cheaply.
"""
import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = Path('fixtures/self-play/featured-izzet-mirror.json')
DECK = Path('docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-izzet-delver.txt')
DESTINATION = Path('artifacts/featured-self-play')
ALGORITHM = 'sha256-counter-le64-rejection-v1'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def source_hashes():
    paths = sorted(p for p in (ROOT / 'crates').rglob('*.rs') if p.relative_to(ROOT / 'crates').parts[1] == 'src')
    paths += sorted((ROOT / 'crates').rglob('Cargo.toml'))
    paths += [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock', Path(__file__).resolve(), ROOT / FIXTURE, ROOT / DECK]
    return {str(p.relative_to(ROOT)): digest(p.read_bytes()) for p in paths}


def archive(raw, label, suffix):
    path = DESTINATION / (label + '-' + digest(raw) + suffix)
    full = ROOT / path
    if full.exists() and full.read_bytes() != raw:
        raise ValueError('Conflicting immutable artifact: ' + str(path))
    if not full.exists():
        full.write_bytes(raw)
    return {'path': str(path), 'sha256': digest(raw)}


def describe_recording(record):
    actions = Counter()
    cast_cards = Counter()
    resolution_choices = Counter()
    for index, decision in enumerate(record['case']['decisions']):
        action = decision['action']
        name = action if isinstance(action, str) else next(iter(action))
        actions[name] += 1
        if name in ('Cast', 'CastAlternative', 'CastCreature', 'CastSpell', 'CastMode', 'CastDividedDamage', 'CastReplicate'):
            actor = 0 if decision['actor'] == 'One' else 1
            hand = record['checkpoints'][index]['observations'][actor]['state']['own_hand']
            cast_cards[next(o['card'] for o in hand if o['id'] == action[name]['spell'])] += 1
        if name == 'Resolve':
            choice = action[name]['choice']
            resolution_choices[choice if isinstance(choice, str) else next(iter(choice))] += 1
    final = record['checkpoints'][-1]['observations'][0]
    progress = final['progress']
    if progress != 'Draw' and not (isinstance(progress, dict) and set(progress) == {'Winner'}):
        raise ValueError('A completed trial has no rules-defined game result')
    return {
        'result': progress, 'decisions': len(record['case']['decisions']),
        'turn': final['turn']['number'], 'life': final['state']['life'],
        'random_outcomes': len(record['case']['opening']['random_outcomes']),
        'engine_source_hash': record['engine_source_hash'], 'content_hash': record['content_hash'],
        'final_state_hash': record['checkpoints'][-1]['state_hash'],
        'action_counts': dict(sorted(actions.items())), 'cast_counts': dict(sorted(cast_cards.items())),
        'resolution_choices': dict(sorted(resolution_choices.items())),
    }


def validate_seeds(seeds):
    if not seeds or any(type(seed) is not int or seed < 0 or seed >= 2**64 for seed in seeds) or len(set(seeds)) != len(seeds):
        raise ValueError('Seeds must be unique unsigned 64-bit integers')


def verify_manifest(manifest, verify_replays=True):
    validate_seeds(manifest['seeds'])
    if manifest['random_algorithm'] != ALGORITHM or manifest['limits'] != {'decisions': 10000, 'work_per_decision': 10000}:
        raise ValueError('Unsupported trial algorithm or limits')
    if manifest['schema'] != 1 or manifest['sources'] != source_hashes():
        raise ValueError('Stale trial sources or manifest schema')
    expected = {(seed, seat) for seed in manifest['seeds'] for seat in ('One', 'Two')}
    found = set()
    runner = ROOT / 'target/debug/mtg-runner'
    if digest(runner.read_bytes()) != manifest['runner_sha256']:
        raise ValueError('Stale compiled runner')
    for run in manifest['runs']:
        key = (run['seed'], run['starting_player'])
        if key in found or key not in expected:
            raise ValueError('Duplicate or unexpected trial')
        found.add(key)
        for field in ('input', 'log'):
            item = run[field]
            if digest((ROOT / item['path']).read_bytes()) != item['sha256']:
                raise ValueError('Corrupt trial ' + field)
        source = json.loads((ROOT / run['input']['path']).read_text())
        baseline = json.loads((ROOT / FIXTURE).read_text())
        baseline['opening']['starting_player'] = run['starting_player']
        if source != baseline:
            raise ValueError('Trial input differs from the exact fixture')
        if run['status'] == 'technical_failure':
            if run['exit_code'] == 0 or 'result' in run or 'recording' in run or 'summary' in run:
                raise ValueError('Technical failure misclassified as a game result')
            continue
        if run['status'] != 'completed' or run['exit_code'] != 0:
            raise ValueError('Inconsistent trial status')
        compressed = (ROOT / run['recording']['path']).read_bytes()
        if digest(compressed) != run['recording']['sha256']:
            raise ValueError('Corrupt compressed recording')
        raw = gzip.decompress(compressed)
        if digest(raw) != run['recording']['uncompressed_sha256']:
            raise ValueError('Corrupt canonical recording')
        record = json.loads(raw)
        if record['case']['opening']['decks'] != source['opening']['decks'] or record['case']['opening']['starting_player'] != run['starting_player']:
            raise ValueError('Recording uses different decks or starting player')
        if describe_recording(record) != run['summary']:
            raise ValueError('Trial summary differs from the recording')
        if verify_replays:
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'recording.json'
                path.write_bytes(raw)
                subprocess.run([str(runner), 'rules-verify', str(path)], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
                repeated = Path(directory) / 'repeated.json'
                subprocess.run([str(runner), 'seeded-self-play', str(ROOT / run['input']['path']), str(run['seed']), str(repeated)], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
                if digest(repeated.read_bytes()) != run['recording']['uncompressed_sha256']:
                    raise ValueError('Seeded policy replay differs from canonical recording')
                print(f"Verified seeded trial {run['seed']} / {run['starting_player']}", flush=True)
    if found != expected:
        raise ValueError('Missing trials')
    if manifest['sources'] != source_hashes() or digest(runner.read_bytes()) != manifest['runner_sha256']:
        raise ValueError('Trial sources or compiled runner changed during verification')


def run(seeds):
    validate_seeds(seeds)
    subprocess.run(['cargo', 'build', '-q', '-p', 'mtg-runner'], cwd=ROOT, check=True)
    runner = ROOT / 'target/debug/mtg-runner'
    source = json.loads((ROOT / FIXTURE).read_text())
    imported = subprocess.run([str(runner), 'import', str(ROOT / DECK)], text=True, capture_output=True, check=True)
    main = json.loads(imported.stdout)['main']
    if any(Counter(cards) != main or len(cards) != 60 for cards in source['opening']['decks']):
        raise ValueError('Fixture no longer matches the exact featured 60-card main deck')
    if source['opening']['random_outcomes']:
        raise ValueError('Seeded input must not contain explicit random outcomes')
    (ROOT / DESTINATION).mkdir(parents=True, exist_ok=True)
    manifest = {
        'schema': 1, 'scope': 'Development main-deck integration only; no sideboarding, match statistics, independent full-game oracle or deck certification',
        'random_algorithm': ALGORITHM, 'sources': source_hashes(), 'runner_sha256': digest(runner.read_bytes()),
        'seeds': seeds, 'limits': {'decisions': 10000, 'work_per_decision': 10000}, 'runs': [],
    }
    for seed in seeds:
        for seat in ('One', 'Two'):
            source['opening']['starting_player'] = seat
            raw_input = (json.dumps(source, indent=2) + '\n').encode()
            input_ref = archive(raw_input, 'input-' + seat, '.json')
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / 'recording.json'
                command = [str(runner), 'seeded-self-play', str(ROOT / input_ref['path']), str(seed), str(output)]
                completed = subprocess.run(command, cwd=ROOT, capture_output=True)
                log = archive(completed.stdout + completed.stderr, f'log-{seed}-{seat}', '.txt')
                entry = {'seed': seed, 'starting_player': seat, 'input': input_ref, 'log': log, 'exit_code': completed.returncode}
                if completed.returncode:
                    entry['status'] = 'technical_failure'
                else:
                    raw = output.read_bytes()
                    record = json.loads(raw)
                    entry.update(status='completed', summary=describe_recording(record))
                    entry['recording'] = {**archive(gzip.compress(raw, mtime=0), f'recording-{seed}-{seat}', '.json.gz'), 'uncompressed_sha256': digest(raw)}
                manifest['runs'].append(entry)
                print(json.dumps({'seed': seed, 'starting_player': seat, 'status': entry['status'], **entry.get('summary', {})}), flush=True)
    verify_manifest(manifest)
    atomic_json(ROOT / DESTINATION / 'manifest.json', manifest)
    return any(run['status'] != 'completed' for run in manifest['runs'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--seeds', default='1,2,3,4,5,6,7,8')
    parser.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.verify:
        verify_manifest(json.loads((ROOT / DESTINATION / 'manifest.json').read_text()))
        print('All trial inputs, sources, summaries and canonical replays verified')
    else:
        raise SystemExit(run([int(value) for value in args.seeds.split(',')]))
