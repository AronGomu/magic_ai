#!/usr/bin/env python3
"""Audit schema 28 -> 29 by reexecution and full legacy snapshot hashes.
Only the explicit public/state departure-history field and checked headers may
change. The Rust audit derives history from actual before/after state transitions.
"""
import argparse
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha, normalize, compare, reference_results
from normalize_oracle import atomic_json
from run_featured_self_play import source_hashes


def require(value, message):
    if not value:
        raise ValueError(message)


def run(output):
    output = output.resolve()
    output.relative_to(ROOT)
    require(not output.exists(), 'Use a fresh output directory')
    output.mkdir(parents=True)
    with (output / 'build.log').open('w') as log:
        subprocess.run(['cargo', 'build', '-p', 'mtg-runner', '-p', 'mtg-desktop', '--examples', '--bins'], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
    sources = source_hashes()
    scripts = {p: sha(ROOT / p) for p in ['tools/verify_revolt_upgrade.py', 'crates/mtg-runner/examples/audit_revolt_upgrade.rs', 'tools/compare_damage_scenarios.py']}
    executables = {p: sha(ROOT / p) for p in ['target/debug/examples/audit_revolt_upgrade', 'target/debug/mtg-runner', 'target/debug/mtg-desktop']}
    evidence = json.loads((ROOT / 'artifacts/flute-evidence.json').read_text())
    baseline_path = 'artifacts/flute-native-upgrade-replay/verification.json'
    report_path = 'artifacts/differential/flute-comparison.json'
    for p in [baseline_path, report_path]:
        require(sha(ROOT / p) == evidence['evidence'][p], 'Changed baseline ' + p)
    baseline = json.loads((ROOT / baseline_path).read_text())
    flute = json.loads((ROOT / report_path).read_text())
    rows = baseline['scenarios'] + [dict(family='flute', scenario=r['scenario'], path=r['rust_recording'], sha256=r['rust_recording_sha256']) for r in flute['cases']]
    require(len(rows) == 181, 'Wrong baseline coverage')
    commands, results, native, exact = [], [], {}, 0

    def execute(args, label):
        result = subprocess.run([str(a) for a in args], cwd=ROOT, capture_output=True)
        path = output / (label + '.log')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(result.stdout + result.stderr)
        commands.append(dict(args=[str(a) for a in args], exit_code=result.returncode, log=str(path.relative_to(ROOT)), sha256=sha(path)))
        require(result.returncode == 0, 'Failed: ' + str(path))
        return result.stdout

    audit = ROOT / 'target/debug/examples/audit_revolt_upgrade'
    for row in rows:
        family, name = row['family'], row['scenario']
        previous = ROOT / row['path']
        require(sha(previous) == row['sha256'], 'Changed baseline recording')
        destination = output / 'scenarios' / family / (name + '.json')
        destination.parent.mkdir(parents=True, exist_ok=True)
        execute([audit, previous, destination], family + '/' + name)
        if family not in native:
            fixtures = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
            inputs = {p.name: sha(p) for p in fixtures.glob('*.json')}
            native[family] = {e: reference_results(ROOT, e, inputs, family, 'authoritative-zones' if family == 'replicate' else None)[0] for e in ['xmage', 'forge']}
        refs = {e: records[name + '.json'] for e, records in native[family].items()}
        old, new = json.loads(previous.read_text()), json.loads(destination.read_text())
        comparison = compare(normalize(new, family), refs)
        require(comparison == compare(normalize(old, family), refs), 'Native projection changed')
        exact += int(comparison['equal'])
        results.append(dict(family=family, scenario=name, path=str(destination.relative_to(ROOT)), sha256=sha(destination), previous=row['path'], previous_sha256=row['sha256'], checkpoints=len(new['checkpoints'])))
    require(exact == 175, 'Wrong native match count')
    print('Verified 181 complete trajectories, including legacy state hashes and derived history', flush=True)
    old_match_path = ROOT / baseline['featured_match']['path']
    require(sha(old_match_path) == baseline['featured_match']['sha256'], 'Changed match baseline')
    old_match = json.loads(old_match_path.read_text())
    require(old_match['match_source_hash'] == evidence['match_source_hash'], 'Unexpected old match engine')
    new_match_path = output / 'featured-match.json'
    execute([ROOT / 'target/debug/mtg-runner', 'controlled-match', ROOT / 'fixtures/matches/featured-izzet-mirror.json', new_match_path], 'match.execute')
    execute([ROOT / 'target/debug/mtg-runner', 'match-verify', new_match_path], 'match.verify')
    new_match = json.loads(new_match_path.read_text())
    require(len(new_match['events']) == len(old_match['events']), 'Match events changed')
    games = 0
    for i, (old, new) in enumerate(zip(old_match['events'], new_match['events'])):
        if set(old) == {'Game'}:
            require(set(new) == {'Game'}, 'Game event changed')
            prior = output / f'match-game-{i}-old.json'
            prior.write_text(json.dumps(old['Game']))
            upgraded = output / f'match-game-{i}-audited.json'
            execute([audit, prior, upgraded], f'match-game-{i}.audit')
            require(json.loads(upgraded.read_text()) == new['Game'], 'Autonomous game differs from audited trajectory')
            games += 1
        else:
            require(old == new, 'Match decision changed')
    require(old_match['schema'] == new_match['schema'] == 1, 'Match schema changed')
    for key in ['engine_source_hash', 'content_hash']:
        require(old_match[key] == evidence[key], 'Unexpected old match header')
        require(new_match[key] == json.loads(upgraded.read_text())[key], 'Match/game header mismatch')
    require(len(new_match['match_source_hash']) == 64 and new_match['match_source_hash'] != old_match['match_source_hash'], 'Expected new verified match source')
    headers = ('events', 'match_source_hash', 'engine_source_hash', 'content_hash')
    require({k:v for k,v in old_match.items() if k not in headers} == {k:v for k,v in new_match.items() if k not in headers}, 'Match body changed')
    require(games == 3, 'Wrong match coverage')
    require(sources == source_hashes(), 'Sources changed during audit')
    require(all(sha(ROOT / p) == h for p,h in {**scripts, **executables}.items()), 'Audit tools changed')
    atomic_json(output / 'verification.json', dict(scope=__doc__, engine_source_hash=new_match['engine_source_hash'], match_source_hash=new_match['match_source_hash'], content_hash=new_match['content_hash'], baseline_evidence={p:sha(ROOT / p) for p in [baseline_path, report_path, 'artifacts/flute-evidence.json']}, sources=sources, scripts=scripts, binaries=executables, scenarios=results, exact_native_matches=exact, unchanged_discrepancies=baseline['unchanged_discrepancies'], commands=commands, featured_match=dict(path=str(new_match_path.relative_to(ROOT)), sha256=sha(new_match_path), games=games), full_goal_complete=False))
    print('Verified all three autonomous match games and every match decision', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    run(parser.parse_args().output)
