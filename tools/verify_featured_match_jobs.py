#!/usr/bin/env python3
"""Bind featured match campaigns to repeated, replay-verified standalone trials.

Run the campaigns first as documented in MATCHES.md. This audit compares complete
canonical recordings and receipts. --replay also reruns all standalone matches.
"""
import argparse
from collections import Counter
import gzip
import json
from pathlib import Path

import run_featured_matches as trials
from normalize_oracle import atomic_json

ROOT = trials.ROOT
BASE = Path('artifacts/gauntlet-featured-matches')
FIXTURE = Path('fixtures/gauntlet/featured-izzet-matches.json')


def raw(path):
    return (ROOT / path).read_bytes()


def value(path):
    return json.loads(raw(path))


def sha(path):
    return trials.digest(raw(path))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify(replay=False):
    standalone = trials.DESTINATION / 'manifest.json'
    manifest = value(standalone)
    trials.verify_manifest(manifest, verify_replays=replay)
    config = value(FIXTURE)
    dirs = [BASE / name for name in ('workers-one', 'workers-two', 'interrupted')]
    campaigns = [value(d / 'campaign.json') for d in dirs]
    require(campaigns[0] == campaigns[1] == campaigns[2], 'Different campaign identities')
    require(campaigns[0]['schema'] == 2 and campaigns[0]['config'] == {'kind': 'Match', 'config': config},
            'Campaign differs from featured match fixture')
    require(campaigns[0]['executable_sha256'] == sha(Path('target/debug/mtg-runner')),
            'Stale campaign binary')
    expected = {(seed, chooser) for seed in config['seeds'] for chooser in ('One', 'Two')}
    runs = {(r['seed'], r['first_chooser']): r for r in manifest['runs']}
    require(set(runs) == expected, 'Different standalone/campaign coverage')
    rows = []
    for seed, chooser in sorted(expected):
        name = f'{seed}-{chooser}.json'
        recordings = [raw(d / 'recordings' / name) for d in dirs]
        run = runs[seed, chooser]
        require(run['status'] == 'completed', 'Standalone match did not complete')
        canonical = gzip.decompress(raw(Path(run['recording']['path'])))
        require(all(r == canonical for r in recordings), 'Whole match bytes differ: ' + name)
        record = json.loads(canonical)
        issued = {k: v for k, v in config.items() if k not in ('decks', 'seeds')}
        issued['setup'] = {'decks': config['decks'], 'seed': seed, 'first_chooser': chooser}
        require(record['config'] == issued, 'Recording differs from issued campaign job')
        digest = trials.digest(canonical)
        input_hash = trials.digest(json.dumps({'kind': 'Match', 'input': record['config']}, indent=2).encode())
        decisions = run['summary']['game_decisions'] + run['summary']['match_decisions']
        for d in dirs:
            receipt = value(d / 'receipts' / name)
            require(receipt['campaign_sha256'] == sha(d / 'campaign.json'), 'Receipt/campaign binding')
            require(receipt['input_hash'] == input_hash, 'Receipt/input binding')
            require(receipt['recording_sha256'] == digest, 'Receipt/recording binding')
            require(receipt['decisions'] == decisions, 'Receipt decision count')
            require(receipt['result'] == {'kind': 'Match', 'outcome': record['result']}, 'Receipt result')
        rows.append({'job': name[:-5], 'recording_sha256': digest, 'result': record['result'],
                     'games': len(run['summary']['games']), 'decisions': decisions})
    records = {}
    filenames = {f'{seed}-{chooser}.json' for seed, chooser in expected}
    for d in dirs:
        receipts = sorted((ROOT / d / 'receipts').glob('*.json'))
        require({p.name for p in receipts} == filenames, 'Unexpected or missing receipt')
        attempts = sorted((ROOT / d / 'attempts').glob('*.json'))
        attempt_values = [json.loads(p.read_bytes()) for p in attempts]
        require(all(a['status'] != 'running' for a in attempt_values), 'Unfinished attempt')
        records[d.name] = {
            'manifest_sha256': sha(d / 'campaign.json'),
            'receipts': {p.name: trials.digest(p.read_bytes()) for p in receipts},
            'attempts': {p.name: trials.digest(p.read_bytes()) for p in attempts},
            'worker_pids': sorted({a['worker_pid'] for a in attempt_values}),
            'statuses': dict(sorted(Counter(a['status'] for a in attempt_values).items())),
        }
    require(len(records['workers-one']['worker_pids']) == 1, 'Single worker was not reused')
    require(len(records['workers-two']['worker_pids']) == 2, 'Two-worker campaign did not use two workers')
    logs = [BASE / name for name in ('workers-one.log', 'workers-two.log', 'resume.log',
                                    'interrupted.log', 'interrupted-resume.log')]
    summaries = [json.loads(raw(p).splitlines()[0]) for p in logs]
    for summary in (summaries[0], summaries[1], summaries[2], summaries[4]):
        require(summary['completed'] == len(expected) and summary['remaining'] == 0
                and not summary['cancelled'] and summary['technical_failures'] == 0,
                'Campaign did not finish cleanly')
    require(summaries[2]['resumed'] == len(expected), 'Completed campaign was not verified on resume')
    cancelled, resumed = summaries[3:]
    require(cancelled['cancelled'] and 0 < cancelled['completed'] < len(expected), 'No partial cancellation')
    require(cancelled['technical_failures'] == 0, 'Cancellation included a technical failure')
    require(resumed['resumed'] == cancelled['completed'], 'Resume did not retain all completed jobs')
    interruption = value(BASE / 'interruption.json')
    require(interruption['first_exit_code'] == 1 and interruption['resume_exit_code'] == 0,
            'Cancellation/resume exit statuses differ')
    require(len(interruption['preserved_receipts']) == cancelled['completed'], 'Missing preserved receipts')
    for name, digest in interruption['preserved_receipts'].items():
        require(sha(BASE / 'interrupted' / 'receipts' / name) == digest, 'Committed receipt changed on resume')
    report = {
        'scope': 'Exact featured registered-75 development mirror matches. Complete bytes agree across '
                 'one worker, two workers, cancellation/resume with three workers, and independently '
                 'repeated standalone matches. No independent match-rule oracle or deck certification.',
        'fixture': str(FIXTURE), 'fixture_sha256': sha(FIXTURE),
        'verifier_sha256': trials.digest(Path(__file__).read_bytes()),
        'runner_sha256': manifest['runner_sha256'], 'sources': manifest['sources'],
        'campaigns': records, 'jobs': rows,
        'logs': {str(p): sha(p) for p in logs},
        'standalone_manifest_sha256': sha(standalone),
        'interruption_sha256': sha(BASE / 'interruption.json'),
    }
    atomic_json(ROOT / BASE / 'equivalence.json', report)
    print(f"Verified {len(rows)} featured matches, {sum(r['games'] for r in rows)} games, "
          f"{sum(r['decisions'] for r in rows)} game and match decisions")


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--replay', action='store_true')
    parser.add_argument('--directory', type=Path, default=ROOT / BASE)
    args = parser.parse_args()
    BASE = args.directory.resolve().relative_to(ROOT)
    verify(args.replay)
