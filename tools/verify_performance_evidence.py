#!/usr/bin/env python3
"""Verify benchmark receipts, coverage, units and canonical correctness bindings."""
import argparse
import json
from pathlib import Path
import statistics
import xml.etree.ElementTree as ET

from compare_damage_scenarios import ROOT, reference_results, sha
from normalize_oracle import atomic_json
from run_featured_self_play import source_hashes
from run_warm_reference import FAMILIES, NAMES


def require(value, message):
    if not value:
        raise ValueError(message)


def positive_int(value):
    return type(value) is int and value > 0


def validate_java_samples(report, families, counts, warmup, samples):
    require(report['schema'] == 1 and positive_int(report['warmup']) and positive_int(report['samples_per_family'])
            and report['warmup'] == warmup and report['samples_per_family'] == samples,
            'Java sample configuration differs')
    require([r['family'] for r in report['rows']] == families, 'Java family coverage differs')
    for row in report['rows']:
        require(positive_int(row['scenarios']) and row['scenarios'] == counts[row['family']] and len(row['samples']) == samples,
                'Java scenario/sample count differs')
        for sample in row['samples']:
            require(positive_int(sample['adapter_batch_ns']) and positive_int(sample['scenario_count'])
                    and sample['scenario_count'] == row['scenarios'],
                    'Invalid Java timing or scenario count')
            require(all(type(sample[k]) is int and sample[k] >= 0
                        for k in ('gc_collections', 'gc_millis', 'heap_used_after_bytes')),
                    'Invalid Java memory/GC counters')


def validate_rust_samples(report, samples):
    require(report['schema'] == 1 and report['debug_assertions'] is False and report['samples_per_case'] == samples,
            'Expected release Rust samples')
    names = [r['input'] for r in report['rows']]
    require(bool(names) and len(names) == len(set(names)), 'Duplicate or empty Rust workload')
    for row in report['rows']:
        require(positive_int(row['decisions']) and positive_int(row['recording_bytes'])
                and len(row['samples']) == samples, 'Invalid Rust counts')
        for sample in row['samples']:
            require(len(sample['action_latencies_ns']) == row['decisions'], 'Missing Rust action timings')
            require(len(sample['selection_latencies_ns']) == (row['decisions'] if row['seed'] is not None else 0),
                    'Missing or unexpected policy timings')
            for field in ('action_latencies_ns', 'selection_latencies_ns'):
                require(all(positive_int(n) for n in sample[field]), 'Invalid decision latency')
            require(sample['engine_actions_ns'] == sum(sample['action_latencies_ns'])
                    and sample['decision_selection_ns'] == sum(sample['selection_latencies_ns']),
                    'Decision timing totals differ')
            stages = ('setup_ns', 'decision_selection_ns', 'engine_actions_ns', 'online_observation_hash_ns',
                      'replay_build_ns', 'json_encode_ns', 'json_decode_ns', 'replay_verify_ns')
            require(all(type(sample[k]) is int and sample[k] >= 0 for k in stages), 'Invalid stage timing')
            require(positive_int(sample['measured_pass_wall_ns'])
                    and sum(sample[k] for k in stages) <= sample['measured_pass_wall_ns']
                    and positive_int(sample['production_pipeline_ns']), 'Invalid wall/pipeline timing')


def verify(base):
    base = base.resolve()
    summaries = {}
    evidence = {}
    for engine in ('xmage', 'forge'):
        directory = base / engine
        receipt = json.loads((directory / 'receipt.json').read_bytes())
        report = json.loads((directory / 'measurements.json').read_bytes())
        plan = json.loads((directory / 'plan.json').read_bytes())
        require(receipt['exit_code'] == 0 and report['engine'] == engine and receipt['engine'] == engine,
                'Reference benchmark failed or engine differs')
        for name, field in [('measurements.json', 'measurements_sha256'), ('plan.json', 'plan_sha256'),
                            ('execution.log', 'log_sha256'), ('test-report.xml', 'report_sha256')]:
            require(sha(directory / name) == receipt[field], 'Corrupt Java benchmark artifact')
        require(sha(ROOT / 'tools/adapters' / engine / 'MagicAiWarmBenchmarkTest.java') == receipt['wrapper_sha256']
                and sha(ROOT / 'tools/run_warm_reference.py') == receipt['driver_sha256'], 'Stale Java benchmark source')
        xml = ET.parse(directory / 'test-report.xml').getroot()
        require({k: int(xml.attrib[k]) for k in ('tests', 'errors', 'failures', 'skipped')}
                == receipt['junit'] == {'tests': 1, 'errors': 0, 'failures': 0, 'skipped': 0},
                'Incomplete Java benchmark test')
        families = [r['family'] for r in plan['families']]
        require(families == list(FAMILIES), 'This full-suite audit requires every current shared family')
        counts = {}
        for family in families:
            fixtures = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
            inputs = {p.name: sha(p) for p in sorted(fixtures.glob('*.json'))}
            references, receipt_hash = reference_results(ROOT, engine, inputs, family)
            proof = receipt['correctness_evidence'][family]
            require(proof['receipt_sha256'] == receipt_hash and proof['inputs'] == inputs
                    and proof['adapter_sha256'] == sha(ROOT / 'tools/adapters' / engine / (NAMES[family] + '.java')),
                    'Stale Java correctness evidence')
            for name, expected in references.items():
                require(json.loads((directory / 'projections' / family / name).read_bytes()) == expected,
                        'Final benchmark projection differs from pinned native result')
            counts[family] = len(inputs)
        validate_java_samples(report, families, counts, plan['warmup'], plan['samples'])
        summaries[engine] = {'families': len(families), 'scenarios': sum(counts.values()),
                             'median_adapter_batch_ms': {r['family']: statistics.median(s['adapter_batch_ns'] for s in r['samples']) / 1e6
                                                         for r in report['rows']}}
        evidence[str((directory / 'receipt.json').relative_to(ROOT))] = sha(directory / 'receipt.json')
    directory = base / 'rust'
    manifest = json.loads((directory / 'manifest.json').read_bytes())
    expected_sources = source_hashes()
    for name in ('tools/run_rust_profile.py', 'tools/run_warm_reference.py', 'crates/mtg-runner/examples/profile.rs'):
        expected_sources[name] = sha(ROOT / name)
    require(manifest['sources'] == expected_sources, 'Stale Rust benchmark sources')
    require(manifest['executable_sha256'] == sha(ROOT / 'target/release/examples/profile'), 'Stale Rust profiler binary')
    names = [r['name'] for r in manifest['runs']]
    require(len(names) == len(set(names)) and {n for n in names if n.startswith('scripted-')}
            == {'scripted-' + f for f in FAMILIES}, 'Rust scripted family coverage differs')
    game_trials = json.loads((ROOT / 'artifacts/featured-self-play/manifest.json').read_bytes())
    self_play = []
    for run in manifest['runs']:
        require(sha(ROOT / run['report']) == run['report_sha256'] and sha(ROOT / run['log']) == run['log_sha256'],
                'Corrupt Rust benchmark artifact')
        report = json.loads((ROOT / run['report']).read_bytes())
        validate_rust_samples(report, manifest['samples'])
        require(report['executable_sha256'] == manifest['executable_sha256'] and report['warmup'] == manifest['warmup'],
                'Rust binary/warmup differs')
        if run['name'].startswith('scripted-'):
            family = run['name'][len('scripted-'):]
            comparison = json.loads((ROOT / 'artifacts/differential' / (family + '-comparison.json')).read_bytes())
            # The established comparison retains known native differences; here
            # only the exact Rust recording hash is required to be unchanged.
            cases = {r['scenario']: r for r in comparison['cases']}
            require({Path(r['input']).stem for r in report['rows']} == set(cases), 'Rust case coverage differs')
            for row in report['rows']:
                known = cases[Path(row['input']).stem]
                require(row['input_sha256'] == sha(Path(row['input'])) == known['scenario_sha256']
                        and row['recording_sha256'] == known['rust_recording_sha256'], 'Rust scripted canonical evidence differs')
        else:
            require(run['name'].startswith('self-play-') and len(report['rows']) == 1, 'Unexpected profile job')
            row = report['rows'][0]
            known = next(r for r in game_trials['runs'] if r['seed'] == row['seed'] and r['starting_player'] == 'One')
            require(row['input_sha256'] == sha(ROOT / 'fixtures/self-play/featured-izzet-mirror.json')
                    and row['recording_sha256'] == known['recording']['uncompressed_sha256'],
                    'Profiled seeded trajectory differs from canonical trial')
            self_play.append({'seed': row['seed'], 'decisions': row['decisions'], 'recording_bytes': row['recording_bytes'],
                              'median_ms': {k: statistics.median(s[k] for s in row['samples']) / 1e6
                                            for k, value in row['samples'][0].items() if k.endswith('_ns') and type(value) is int}})
    require(bool(self_play), 'Missing full-game policy/recording profile')
    summaries['rust'] = {'families': len(FAMILIES), 'self_play': self_play}
    evidence[str((directory / 'manifest.json').relative_to(ROOT))] = sha(directory / 'manifest.json')
    result = {'schema': 1, 'scope': 'Validated diagnostic timings and exact canonical workload bindings. '
              'Java adapter and Rust component boundaries differ; no cross-engine speedup or release gate.',
              'summaries': summaries, 'evidence': evidence, 'verifier_sha256': sha(Path(__file__))}
    atomic_json(base / 'audit.json', result)
    print('Verified warm benchmark evidence for both Java engines and the release Rust profiler')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory', type=Path, default=ROOT / 'artifacts/performance/warm-all')
    verify(parser.parse_args().directory)
