#!/usr/bin/env python3
"""Reexecute archived shared scenarios and exercise the verified replay executable.

Old recordings are preserved. Only the top-level engine source fingerprint may
differ in the comparison: the new desktop dependency edges changed Cargo.lock,
which is deliberately part of the rules fingerprint. Never rewrite a recording
to bypass verification; every new recording is produced by the current runner.
"""
import argparse
import json
from pathlib import Path
import subprocess

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from normalize_oracle import atomic_json
from run_featured_self_play import source_hashes
from run_warm_reference import FAMILIES


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validation_sources():
    sources = source_hashes()
    for path in ('tools/verify_desktop_replay.py', 'tools/compare_damage_scenarios.py'):
        sources[path] = sha(ROOT / path)
    return sources


def run(output, replicate_variant=None):
    if replicate_variant not in (None, 'authoritative-zones'):
        raise ValueError('Unknown replicate projection variant')
    output = output.resolve()
    output.relative_to(ROOT)
    require(not output.exists(), 'Use a new output directory; archived evidence is preserved')
    output.mkdir(parents=True)
    with (output / 'build.log').open('w') as log:
        subprocess.run(['cargo', 'build', '-p', 'mtg-runner', '-p', 'mtg-desktop'], cwd=ROOT,
                       stdout=log, stderr=subprocess.STDOUT, check=True)
    sources = validation_sources()
    runner = ROOT / 'target/debug/mtg-runner'
    desktop = ROOT / 'target/debug/mtg-desktop'
    binaries = {str(p.relative_to(ROOT)): sha(p) for p in (runner, desktop)}
    commands = []

    def execute(arguments, log_name, expected=0):
        path = output / log_name
        path.parent.mkdir(parents=True, exist_ok=True)
        result = subprocess.run([str(a) for a in arguments], cwd=ROOT, capture_output=True)
        path.write_bytes(result.stdout)
        errors = path.with_suffix(path.suffix + '.stderr')
        errors.write_bytes(result.stderr)
        commands.append({'command': [str(a) for a in arguments], 'exit_code': result.returncode,
                         'stdout': str(path.relative_to(ROOT)), 'stdout_sha256': sha(path),
                         'stderr': str(errors.relative_to(ROOT)), 'stderr_sha256': sha(errors)})
        require(result.returncode == expected, 'Command failed: ' + str(arguments[:2]) + '\n'
                + result.stderr.decode(errors='replace')[-2000:])
        return result.stdout

    rows, previous_hashes, current_hashes = [], set(), set()
    baselines = {}
    exact = 0
    discrepancies = []
    for family in FAMILIES:
        variant = replicate_variant if family == 'replicate' else None
        path = ROOT / 'artifacts/differential' / (family + ('-' + variant if variant else '') + '-comparison.json')
        baseline = json.loads(path.read_bytes())
        baselines[str(path.relative_to(ROOT))] = sha(path)
        fixtures = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
        inputs = {p.name: sha(p) for p in fixtures.glob('*.json')}
        references = {}
        for engine in ('xmage', 'forge'):
            references[engine], receipt = reference_results(ROOT, engine, inputs, family, variant)
            require(receipt == baseline['reference_receipts'][engine], 'Changed native receipt')
        require({c['scenario'] + '.json' for c in baseline['cases']} == set(inputs), 'Incomplete family coverage')
        for old in baseline['cases']:
            name = old['scenario']
            previous_path = ROOT / old['rust_recording']
            require(sha(previous_path) == old['rust_recording_sha256'], 'Corrupt archived Rust recording')
            require(inputs[name + '.json'] == old['scenario_sha256'], 'Changed scenario input')
            prefix = f'scenarios/{family}/{name}'
            current_path = output / (prefix + '.json')
            current_path.parent.mkdir(parents=True, exist_ok=True)
            execute([runner, 'rules-scenario', fixtures / (name + '.json'), current_path], prefix + '.execute.log')
            execute([runner, 'rules-verify', current_path], prefix + '.verify.log')
            current = json.loads(current_path.read_bytes())
            previous = json.loads(previous_path.read_bytes())
            previous_hashes.add(previous['engine_source_hash'])
            current_hashes.add(current['engine_source_hash'])
            require({k: v for k, v in previous.items() if k != 'engine_source_hash'}
                    == {k: v for k, v in current.items() if k != 'engine_source_hash'},
                    'Recording trajectory changed: ' + name)
            projection = compare(normalize(current, family), {e: r[name + '.json'] for e, r in references.items()})
            require(all(old[k] == v for k, v in projection.items()), 'Native comparison changed: ' + name)
            if projection['equal']:
                exact += 1
            else:
                discrepancies.append({'family': family, 'scenario': name, 'differences': projection['differences']})
            last = len(current['checkpoints']) - 1
            rendered = json.loads(execute([desktop, current_path, '--game', '1', '--checkpoint', str(last)], prefix + '.frame.json'))
            require(rendered['verified'] and rendered['inspection'] is None and rendered['frame']['at_end'], 'Invalid public presentation')
            require(rendered['frame']['content']['Game']['observation'] == current['checkpoints'][last]['observations'][0],
                    'Presentation observation differs')
            rows.append({'family': family, 'scenario': name, 'input_sha256': inputs[name + '.json'],
                         'previous_recording': str(previous_path.relative_to(ROOT)), 'previous_sha256': sha(previous_path),
                         'recording': str(current_path.relative_to(ROOT)), 'sha256': sha(current_path),
                         'checkpoints': last + 1})
        print('Verified desktop family', family, flush=True)
    expected_exact = 121 if replicate_variant else 120
    require(len(rows) == 127 and exact == expected_exact and len(discrepancies) == 127 - expected_exact,
            'Unexpected shared coverage')
    require(len(current_hashes) == 1, 'Mixed current engine fingerprints')
    require(len(previous_hashes) == 1 or
            (replicate_variant and len(previous_hashes) == 2 and current_hashes < previous_hashes),
            'Unexpected historical engine fingerprints')
    if previous_hashes != current_hashes:
        rejected = execute([desktop, ROOT / rows[0]['previous_recording']], 'old-build-rejection.log', expected=1)
        require(not rejected, 'Incompatible recording produced a frame')

    fixture = ROOT / 'fixtures/matches/featured-izzet-mirror.json'
    match_path = output / 'featured-match.json'
    execute([runner, 'controlled-match', fixture, match_path], 'match.execute.log')
    execute([runner, 'match-verify', match_path], 'match.verify.log')
    record = json.loads(match_path.read_bytes())
    final = len(record['events']) + sum(len(e['Game']['checkpoints']) for e in record['events'] if 'Game' in e)
    rendered = json.loads(execute([desktop, match_path, '--frame', str(final)], 'match.final-frame.json'))
    require(rendered['verified'] and rendered['inspection'] is None and rendered['frame']['at_end'], 'Incomplete match presentation')
    require(rendered['frame']['content']['Match']['score'] == record['result'], 'Displayed match score differs')
    cursor = 0
    private = None
    for event in record['events']:
        if 'Game' in event:
            cursor += len(event['Game']['checkpoints']) + 1
        else:
            cursor += 1
            decision = event['Decision']
            if isinstance(decision['action'], dict) and 'Sideboard' in decision['action']:
                private = (cursor, 'two' if decision['actor'] == 'One' else 'one')
                break
    require(private is not None, 'No sideboard privacy checkpoint exercised')
    arguments = [desktop, match_path, '--frame', str(private[0]), '--player', private[1]]
    plain = json.loads(execute(arguments, 'match.private-frame.json'))
    inspected = json.loads(execute(arguments + ['--inspect'], 'match.inspected-frame.json'))
    require(plain['frame'] == inspected['frame'] and plain['inspection'] is None and inspected['inspection'] is not None,
            'Inspector altered ordinary presentation')
    require(plain['frame']['content']['Match']['previous_decision']['action'] is None, 'Private sideboard payload leaked')
    require(validation_sources() == sources, 'Source changed during validation')
    require(all(sha(ROOT / p) == h for p, h in binaries.items()), 'Binary changed during validation')
    require(all(sha(ROOT / p) == h for p, h in baselines.items()), 'Baseline changed during validation')
    result = {'schema': 2 if replicate_variant else 1, 'scope': 'Verified game/match presentation model and diagnostic CLI, not graphical or human play acceptance.',
              'replicate_projection_variant': replicate_variant,
              'sources': sources, 'binaries': binaries, 'baselines': baselines, 'commands': commands,
              'old_engine_source_hash': next(iter(previous_hashes)) if len(previous_hashes) == 1 else None,
              'baseline_engine_source_hashes': sorted(previous_hashes), 'engine_source_hash': next(iter(current_hashes)),
              'normalizations': ['top-level engine_source_hash only; all new records independently reexecuted and verified'],
              'scenarios': rows, 'exact_native_matches': exact, 'known_discrepancies': discrepancies,
              'featured_match': {'fixture': str(fixture.relative_to(ROOT)), 'fixture_sha256': sha(fixture),
                                 'recording': str(match_path.relative_to(ROOT)), 'sha256': sha(match_path),
                                 'games': record['result']['games'], 'result': record['result'], 'frame_count': final + 1}}
    atomic_json(output / 'verification.json', result)
    print('Verified 127 scenario presentations and one complete featured match; original evidence preserved', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=ROOT / 'artifacts/desktop-replay')
    parser.add_argument('--replicate-variant', choices=['authoritative-zones'])
    args = parser.parse_args()
    run(args.output, args.replicate_variant)
