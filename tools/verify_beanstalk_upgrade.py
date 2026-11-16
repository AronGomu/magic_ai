#!/usr/bin/env python3
"""Verify schema-25 re-execution against the preserved schema-24 checkpoint.

This is a bounded evidence comparison, not a recording converter. Every new
recording is generated and independently verified by the current executable.
Only explicitly checked recording headers may differ; complete cases, decisions,
state hashes, observations and prompts must be equal.
"""
import argparse
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from normalize_oracle import atomic_json
from run_featured_self_play import source_hashes

OLD_ENGINE = 'a2d9f5aff445e4204c3b9be59594aca0810f72552554be40173293d03f9ec7c4'
OLD_MATCH = '1fdcf0067220641dd655e229ed81ed363b77d3cd38eabe911a26e4a3d88a0bbb'
OLD_TURNS = '9cc421e1159d78770853012e3b1423e1389ba95a9d0c4bcae79948745a1121f3'
NEW_TURNS = '8d9d6342f5f27844dd48242b5e0366db5a3e0f8fcfb445a450b3a0a8565a6607'
DAMAGE = '31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78'
BASELINE = 'artifacts/entry-upgrade-replay/verification.json'


def require(value, message):
    if not value:
        raise ValueError(message)


def unchanged_rules(previous, current, engine):
    damage = previous['case'].get('flow', 'DamageBoundary') == 'DamageBoundary'
    old_content, new_content = (DAMAGE, DAMAGE) if damage else (OLD_TURNS, NEW_TURNS)
    keys = ('schema', 'engine_source_hash', 'content_hash')
    require(tuple(previous[k] for k in keys) == (24, OLD_ENGINE, old_content), 'Unexpected old rules header')
    require(tuple(current[k] for k in keys) == (25, engine, new_content), 'Unexpected new rules header')
    require({k: v for k, v in previous.items() if k not in keys}
            == {k: v for k, v in current.items() if k not in keys}, 'Rules trajectory changed')


def unchanged_match(previous, current, engine):
    require(previous['schema'] == current['schema'] == 1, 'Match schema changed')
    require(previous['match_source_hash'] == OLD_MATCH, 'Unexpected old match source')
    require(len(current['match_source_hash']) == 64 and current['match_source_hash'] != OLD_MATCH,
            'Expected new match source fingerprint')
    require((previous['engine_source_hash'], previous['content_hash']) == (OLD_ENGINE, OLD_TURNS),
            'Unexpected old match header')
    require((current['engine_source_hash'], current['content_hash']) == (engine, NEW_TURNS),
            'Unexpected new match header')
    keys = ('match_source_hash', 'engine_source_hash', 'content_hash', 'events')
    require({k: v for k, v in previous.items() if k not in keys}
            == {k: v for k, v in current.items() if k not in keys}, 'Match configuration/result changed')
    require(len(previous['events']) == len(current['events']), 'Match event count changed')
    for old, new in zip(previous['events'], current['events']):
        if set(old) == {'Game'}:
            require(set(new) == {'Game'}, 'Game event changed')
            unchanged_rules(old['Game'], new['Game'], engine)
        else:
            require(old == new, 'Match decision changed')



def load_baseline(previous):
    """Unify 134 upgraded records and eleven new entry records without editing either."""
    report_path = ROOT / 'artifacts/differential/entry-comparison.json'
    evidence = json.loads((ROOT / 'artifacts/entry-evidence.json').read_text())['evidence']
    require(sha(report_path) == evidence[str(report_path.relative_to(ROOT))], 'Changed entry baseline')
    entry = json.loads(report_path.read_text())
    # The preceding bounded verifier supplies immutable input hashes for its
    # inherited 134 records; bind both its source and predecessor index first.
    from verify_entry_upgrade import load_baseline as previous_baseline, BASELINE as previous_index
    require(sha(ROOT / 'tools/verify_entry_upgrade.py') == evidence['tools/verify_entry_upgrade.py'], 'Changed previous verifier')
    require(sha(ROOT / previous_index) == previous['baseline_evidence'][previous_index], 'Changed previous index')
    inherited = previous_baseline(json.loads((ROOT / previous_index).read_text()))
    inputs = {(r['family'], r['scenario']): r['input_sha256'] for r in inherited['scenarios']}
    rows = [{**r, 'recording': r['path'], 'input_sha256': inputs[(r['family'], r['scenario'])]} for r in previous['scenarios']]
    rows += [{'family': 'entry', 'scenario': r['scenario'], 'recording': r['rust_recording'],
              'sha256': r['rust_recording_sha256'], 'input_sha256': r['scenario_sha256']} for r in entry['cases']]
    baselines = {p: h for p, h in previous['baseline_evidence'].items() if p.endswith('-comparison.json')}
    baselines[str(report_path.relative_to(ROOT))] = sha(report_path)
    return {'scenarios': rows, 'baselines': baselines, 'known_discrepancies': previous['unchanged_discrepancies'],
            'featured_match': {**previous['featured_match'], 'recording': previous['featured_match']['path'],
                               'fixture': 'fixtures/matches/featured-izzet-mirror.json'}}


def run(output):
    output = output.resolve()
    output.relative_to(ROOT)
    require(not output.exists(), 'Use a new output directory')
    output.mkdir(parents=True)
    with (output / 'build.log').open('w') as log:
        subprocess.run(['cargo', 'build', '-p', 'mtg-runner', '-p', 'mtg-desktop'], cwd=ROOT,
                       stdout=log, stderr=subprocess.STDOUT, check=True)
    sources = source_hashes()
    scripts = {name: sha(ROOT / name) for name in ('tools/verify_beanstalk_upgrade.py', 'tools/compare_damage_scenarios.py')}
    binaries = {name: sha(ROOT / name) for name in ('target/debug/mtg-runner', 'target/debug/mtg-desktop')}
    baseline_path = ROOT / BASELINE
    expected = json.loads((ROOT / 'artifacts/entry-evidence.json').read_text())['evidence'][BASELINE]
    require(sha(baseline_path) == expected, 'Changed verified baseline')
    baseline = load_baseline(json.loads(baseline_path.read_text()))
    commands, evidence, rows = [], {BASELINE: expected}, []
    for path, digest in baseline['baselines'].items():
        require(sha(ROOT / path) == digest, 'Changed native comparison baseline')
        evidence[path] = digest

    def execute(args, label, expected_code=0):
        result = subprocess.run([str(x) for x in args], cwd=ROOT, capture_output=True)
        path = output / (label + '.log')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(result.stdout + result.stderr)
        commands.append({'args': [str(x) for x in args], 'exit_code': result.returncode,
                         'log': str(path.relative_to(ROOT)), 'sha256': sha(path)})
        require(result.returncode == expected_code, 'Command failed: ' + str(path))
        return result.stdout

    runner, desktop = ROOT / 'target/debug/mtg-runner', ROOT / 'target/debug/mtg-desktop'
    engine, references, exact = None, {}, 0
    for row in baseline['scenarios']:
        family, name = row['family'], row['scenario']
        fixture_dir = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
        fixture = fixture_dir / (name + '.json')
        require(sha(fixture) == row['input_sha256'], 'Changed scenario')
        previous_path = ROOT / row['recording']
        require(sha(previous_path) == row['sha256'], 'Changed old record')
        evidence[row['recording']] = row['sha256']
        if family not in references:
            inputs = {p.name: sha(p) for p in fixture_dir.glob('*.json')}
            variant = 'authoritative-zones' if family == 'replicate' else None
            references[family] = {}
            comparison_path = ROOT / 'artifacts/differential' / (family + ('-' + variant if variant else '') + '-comparison.json')
            comparison_baseline = json.loads(comparison_path.read_text())
            for native in ('xmage', 'forge'):
                references[family][native], receipt = reference_results(ROOT, native, inputs, family, variant)
                require(receipt == comparison_baseline['reference_receipts'][native], 'Native receipt changed')
        path = output / 'scenarios' / family / (name + '.json')
        path.parent.mkdir(parents=True, exist_ok=True)
        execute([runner, 'rules-scenario', fixture, path], name + '.execute')
        execute([runner, 'rules-verify', path], name + '.verify')
        old, new = json.loads(previous_path.read_text()), json.loads(path.read_text())
        engine = engine or new['engine_source_hash']
        unchanged_rules(old, new, engine)
        refs = {e: v[name + '.json'] for e, v in references[family].items()}
        comparison = compare(normalize(new, family), refs)
        require(comparison == compare(normalize(old, family), refs), 'Native projection changed')
        exact += int(comparison['equal'])
        rendered = json.loads(execute([desktop, path, '--game', '1', '--checkpoint', str(len(new['checkpoints']) - 1)], name + '.frame'))
        require(rendered['verified'] and rendered['frame']['at_end'], 'Unverified desktop frame')
        require(rendered['frame']['content']['Game']['observation'] == new['checkpoints'][-1]['observations'][0],
                'Wrong desktop observation')
        rows.append({'family': family, 'scenario': name, 'path': str(path.relative_to(ROOT)), 'sha256': sha(path)})
    require(len(rows) == 145 and exact == 139, 'Unexpected regression coverage')
    execute([desktop, ROOT / baseline['scenarios'][0]['recording']], 'old-schema-rejection', 1)
    print('Verified 145 unchanged complete trajectories and desktop frames', flush=True)

    old_match_path = ROOT / baseline['featured_match']['recording']
    require(sha(old_match_path) == baseline['featured_match']['sha256'], 'Changed old match')
    evidence[str(old_match_path.relative_to(ROOT))] = sha(old_match_path)
    match_path = output / 'featured-match.json'
    execute([runner, 'controlled-match', ROOT / baseline['featured_match']['fixture'], match_path], 'match.execute')
    execute([runner, 'match-verify', match_path], 'match.verify')
    new_match = json.loads(match_path.read_text())
    unchanged_match(json.loads(old_match_path.read_text()), new_match, engine)
    final = len(new_match['events']) + sum(len(e['Game']['checkpoints']) for e in new_match['events'] if 'Game' in e)
    rendered = json.loads(execute([desktop, match_path, '--frame', str(final)], 'match.frame'))
    require(rendered['verified'] and rendered['frame']['at_end'], 'Unverified final match frame')
    for family, values in references.items():
        fixture_dir = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
        inputs = {p.name: sha(p) for p in fixture_dir.glob('*.json')}
        variant = 'authoritative-zones' if family == 'replicate' else None
        for native, previous in values.items():
            current, _ = reference_results(ROOT, native, inputs, family, variant)
            require(current == previous, 'Native evidence changed during verification')
    require(source_hashes() == sources, 'Sources changed during verification')
    require(all(sha(ROOT / p) == h for p, h in {**scripts, **binaries, **evidence}.items()), 'Evidence changed during verification')
    atomic_json(output / 'verification.json', {
        'schema': 1, 'scope': 'Schema-24 to schema-25 full trajectory comparison; no rewriting or general normalization.',
        'engine_source_hash': engine, 'match_source_hash': new_match['match_source_hash'],
        'content_hash': NEW_TURNS, 'sources': sources, 'scripts': scripts, 'binaries': binaries,
        'baseline_evidence': evidence, 'commands': commands, 'scenarios': rows,
        'exact_native_matches': exact, 'unchanged_discrepancies': baseline['known_discrepancies'],
        'featured_match': {'path': str(match_path.relative_to(ROOT)), 'sha256': sha(match_path),
                           'games': new_match['result']['games'], 'frames': final + 1},
    })
    print('Verified unchanged featured match, including every decision and game checkpoint', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    run(parser.parse_args().output)
