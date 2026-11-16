#!/usr/bin/env python3
"""Run release-build component timings and bind them to sources and workloads."""
import argparse
import json
from pathlib import Path
import subprocess

from normalize_oracle import atomic_json
from run_featured_self_play import ROOT, source_hashes, digest
from run_warm_reference import FAMILIES, host_metadata


def run(output, families, seeds, warmup, samples):
    if not families or len(set(families)) != len(families) or any(f not in FAMILIES for f in families):
        raise ValueError('Unique supported families required')
    if not seeds or len(set(seeds)) != len(seeds) or any(type(s) is not int or not 0 <= s < 2**64 for s in seeds):
        raise ValueError('Unique unsigned 64-bit seeds required')
    if not 1 <= warmup <= 10000 or not 1 <= samples <= 10000:
        raise ValueError('Positive bounded warmup/sample counts required')
    output = output.resolve()
    output.relative_to(ROOT)
    if output.exists() and any(output.iterdir()):
        raise ValueError('A new profile output directory is required')
    output.mkdir(parents=True, exist_ok=True)
    command = ['cargo', 'build', '--release', '-p', 'mtg-runner', '--example', 'profile']
    with (output / 'build.log').open('w') as stream:
        subprocess.run(command, cwd=ROOT, check=True, stdout=stream, stderr=subprocess.STDOUT)
    binary = ROOT / 'target/release/examples/profile'
    sources = source_hashes()
    for path in (Path(__file__).resolve(), ROOT / 'crates/mtg-runner/examples/profile.rs', ROOT / 'tools/run_warm_reference.py'):
        sources[str(path.relative_to(ROOT))] = digest(path.read_bytes())
    manifest = {'schema': 1, 'scope': 'Release diagnostic component and production-path timings. '
                'Scripted scenarios and seeded featured main-deck games; no complete release roster or performance gate.',
                'sources': sources, 'executable_sha256': digest(binary.read_bytes()),
                'host': host_metadata(), 'warmup': warmup, 'samples': samples,
                'rustc': subprocess.check_output(['rustc', '-Vv'], text=True), 'runs': []}
    jobs = [('scripted-' + family, ['scripted', str(ROOT / 'fixtures' / ('rules' if family == 'damage' else family))])
            for family in families]
    jobs += [('self-play-' + str(seed), ['self-play', str(ROOT / 'fixtures/self-play/featured-izzet-mirror.json'), str(seed)])
             for seed in seeds]
    for name, args in jobs:
        report_path = output / (name + '.json')
        command = [str(binary), *args, str(warmup), str(samples), str(report_path)]
        log = output / (name + '.log')
        with log.open('w') as stream:
            subprocess.run(command, cwd=ROOT, check=True, stdout=stream, stderr=subprocess.STDOUT)
        report = json.loads(report_path.read_bytes())
        if report['debug_assertions'] or report['executable_sha256'] != manifest['executable_sha256']:
            raise ValueError('Expected the pinned release profiler')
        for row in report['rows']:
            if digest(Path(row['input']).read_bytes()) != row['input_sha256'] or len(row['samples']) != samples:
                raise ValueError('Changed profile input or missing samples')
            for sample in row['samples']:
                if len(sample['action_latencies_ns']) != row['decisions']:
                    raise ValueError('Incomplete action timing sample')
                if row['seed'] is not None and len(sample['selection_latencies_ns']) != row['decisions']:
                    raise ValueError('Incomplete policy selection timing sample')
        manifest['runs'].append({'name': name, 'command': command, 'report': str(report_path.relative_to(ROOT)),
                                 'report_sha256': digest(report_path.read_bytes()),
                                 'log': str(log.relative_to(ROOT)), 'log_sha256': digest(log.read_bytes())})
        print(name + ': validated ' + str(len(report['rows'])) + ' cases', flush=True)
    for name, expected in sources.items():
        if digest((ROOT / name).read_bytes()) != expected:
            raise ValueError('Profile source changed during measurement: ' + name)
    if digest(binary.read_bytes()) != manifest['executable_sha256']:
        raise ValueError('Profile executable changed during measurement')
    atomic_json(output / 'manifest.json', manifest)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--families', nargs='+', choices=FAMILIES, default=['damage', 'combat', 'heat', 'talent', 'replicate'])
    parser.add_argument('--seeds', type=int, nargs='+', default=[1, 2])
    parser.add_argument('--warmup', type=int, default=3)
    parser.add_argument('--samples', type=int, default=5)
    args = parser.parse_args()
    run(args.output, args.families, args.seeds, args.warmup, args.samples)
