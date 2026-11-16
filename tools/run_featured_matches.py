#!/usr/bin/env python3
"""Reproducible development matches with the exact featured registered 75.

The fixed observed-card plan is integration coverage, not a competitive policy
or full-deck qualification. Complete recordings contain private information.
"""
import argparse
from collections import Counter
import copy
import gzip
import json
from pathlib import Path
import subprocess
import tempfile

from normalize_oracle import atomic_json
from run_featured_self_play import (
    DECK, ROOT, describe_recording, digest, source_hashes, validate_seeds,
)

FIXTURE = Path('fixtures/matches/featured-izzet-mirror.json')
DESTINATION = Path('artifacts/featured-matches')


def sources():
    result = source_hashes()
    for path in (ROOT / FIXTURE, Path(__file__).resolve()):
        result[str(path.relative_to(ROOT))] = digest(path.read_bytes())
    return result


def fixture(runner):
    config = json.loads((ROOT / FIXTURE).read_text())
    imported = subprocess.run(
        [str(runner), 'import', str(ROOT / DECK)], check=True,
        capture_output=True, text=True,
    )
    deck = json.loads(imported.stdout)
    if (sum(deck['main'].values()), sum(deck['sideboard'].values())) != (60, 15):
        raise ValueError('Featured registration must contain 60 main and 15 sideboard cards')
    if config['setup']['decks'] != [deck, deck]:
        raise ValueError('Match fixture differs from the exact featured registration')
    return config


def describe_match(record):
    games, exchanges = [], []
    seen = [set(), set()]
    for event in record['events']:
        if 'Game' in event:
            game = event['Game']
            games.append({
                'number': len(games) + 1,
                'starting_player': game['case']['opening']['starting_player'],
                'decks': [dict(sorted(Counter(d).items())) for d in game['case']['opening']['decks']],
                **describe_recording(game),
            })
            for checkpoint in game['checkpoints']:
                for i, actor in enumerate(('One', 'Two')):
                    seen[i].update(
                        obj['card'] for obj in checkpoint['observations'][i]['state']['public_objects']
                        if obj['owner'] != actor
                    )
        elif 'Sideboard' in event['Decision']['action']:
            decision = event['Decision']
            i = ('One', 'Two').index(decision['actor'])
            main = Counter(decision['action']['Sideboard']['main'])
            registered = Counter(record['config']['setup']['decks'][i]['main'])
            exchanges.append({
                'after_game': len(games), 'actor': decision['actor'],
                'seen_opponent': sorted(seen[i]),
                'bring_in': dict(sorted((main - registered).items())),
                'take_out': dict(sorted((registered - main).items())),
            })
    return {
        'result': record['result'], 'games': games, 'sideboarding': exchanges,
        'game_decisions': sum(g['decisions'] for g in games),
        'match_decisions': sum('Decision' in e for e in record['events']),
        'match_source_hash': record['match_source_hash'],
        'engine_source_hash': record['engine_source_hash'],
        'content_hash': record['content_hash'],
    }


def archive(raw, label, suffix):
    path = DESTINATION / (label + '-' + digest(raw) + suffix)
    target = ROOT / path
    if target.exists():
        if target.read_bytes() != raw:
            raise ValueError('Conflicting immutable artifact: ' + str(path))
    else:
        target.write_bytes(raw)
    return {'path': str(path), 'sha256': digest(raw)}


def checked_bytes(item):
    raw = (ROOT / item['path']).read_bytes()
    if digest(raw) != item['sha256']:
        raise ValueError('Corrupt artifact: ' + item['path'])
    return raw


def verify_manifest(manifest, verify_replays=True):
    validate_seeds(manifest['seeds'])
    runner = ROOT / 'target/debug/mtg-runner'
    if manifest['schema'] != 1 or manifest['sources'] != sources():
        raise ValueError('Stale match sources or schema')
    if manifest['runner_sha256'] != digest(runner.read_bytes()):
        raise ValueError('Stale compiled runner')
    base = fixture(runner)
    expected = {(s, p) for s in manifest['seeds'] for p in ('One', 'Two')}
    found = set()
    for run in manifest['runs']:
        key = run['seed'], run['first_chooser']
        if key not in expected or key in found:
            raise ValueError('Duplicate or unexpected match')
        found.add(key)
        config = copy.deepcopy(base)
        config['setup'].update(seed=run['seed'], first_chooser=run['first_chooser'])
        if json.loads(checked_bytes(run['input'])) != config:
            raise ValueError('Match input differs from the exact fixture')
        checked_bytes(run['log'])
        if run['status'] == 'technical_failure':
            if run['exit_code'] == 0 or any(k in run for k in ('summary', 'recording', 'result')):
                raise ValueError('Technical failure misclassified as a match result')
            continue
        if run['status'] != 'completed' or run['exit_code'] != 0:
            raise ValueError('Inconsistent match status')
        raw = gzip.decompress(checked_bytes(run['recording']))
        if digest(raw) != run['recording']['uncompressed_sha256']:
            raise ValueError('Corrupt canonical match recording')
        record = json.loads(raw)
        if record['config'] != config or record['result']['winner'] not in ('One', 'Two'):
            raise ValueError('Different match input or incomplete match')
        if describe_match(record) != run['summary']:
            raise ValueError('Match summary differs from recording')
        if verify_replays:
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'recording.json'
                path.write_bytes(raw)
                subprocess.run([str(runner), 'match-verify', str(path)], cwd=ROOT, check=True,
                               stdout=subprocess.DEVNULL)
                repeated = Path(directory) / 'repeated.json'
                subprocess.run([str(runner), 'controlled-match', str(ROOT / run['input']['path']),
                                str(repeated)], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
                if repeated.read_bytes() != raw:
                    raise ValueError('Seeded match repetition differs from canonical recording')
                print(f'Verified featured match {key[0]} / {key[1]}', flush=True)
    if found != expected:
        raise ValueError('Missing match trials')
    if manifest['sources'] != sources() or manifest['runner_sha256'] != digest(runner.read_bytes()):
        raise ValueError('Sources or compiled runner changed during verification')


def run(seeds):
    validate_seeds(seeds)
    subprocess.run(['cargo', 'build', '-q', '-p', 'mtg-runner'], cwd=ROOT, check=True)
    runner = ROOT / 'target/debug/mtg-runner'
    base = fixture(runner)
    (ROOT / DESTINATION).mkdir(parents=True, exist_ok=True)
    manifest = {
        'schema': 1, 'scope': 'Featured registered-75 development mirror matches with a fixed observed-card plan. '
        'No competitive strength claim, independent full-match oracle, or deck certification.',
        'sources': sources(), 'runner_sha256': digest(runner.read_bytes()),
        'seeds': seeds, 'runs': [],
    }
    for seed in seeds:
        for chooser in ('One', 'Two'):
            config = copy.deepcopy(base)
            config['setup'].update(seed=seed, first_chooser=chooser)
            label = f'{seed}-{chooser}'
            inp = archive((json.dumps(config, indent=2) + '\n').encode(), 'input-' + label, '.json')
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / 'recording.json'
                result = subprocess.run([str(runner), 'controlled-match', str(ROOT / inp['path']),
                                         str(output)], cwd=ROOT, capture_output=True)
                row = {'seed': seed, 'first_chooser': chooser, 'input': inp,
                       'exit_code': result.returncode,
                       'log': archive(result.stdout + result.stderr, 'log-' + label, '.txt')}
                if result.returncode:
                    row['status'] = 'technical_failure'
                else:
                    raw = output.read_bytes()
                    row.update(status='completed', summary=describe_match(json.loads(raw)))
                    row['recording'] = {**archive(gzip.compress(raw, mtime=0), 'recording-' + label, '.json.gz'),
                                        'uncompressed_sha256': digest(raw)}
                manifest['runs'].append(row)
                print(json.dumps({'seed': seed, 'first_chooser': chooser, 'status': row['status'],
                                  'result': row.get('summary', {}).get('result')}), flush=True)
    # A separate repetition and rules replay are required before publishing success.
    verify_manifest(manifest)
    atomic_json(ROOT / DESTINATION / 'manifest.json', manifest)
    return any(r['status'] != 'completed' for r in manifest['runs'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--seeds', nargs='+', type=int, default=[1, 2, 3, 4])
    parser.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.verify:
        verify_manifest(json.loads((ROOT / DESTINATION / 'manifest.json').read_text()))
    else:
        raise SystemExit(run(args.seeds))
