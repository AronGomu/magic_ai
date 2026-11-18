#!/usr/bin/env python3
"""Build and audit repeated warm Rust processes for the pinned F01 workload on Linux."""
import argparse
from contextlib import contextmanager
from datetime import datetime, timezone
import fcntl
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
from time import perf_counter_ns

from normalize_oracle import atomic_json
from run_warm_reference import ROOT, host_metadata

FIXTURES = Path('fixtures/performance/f01')
PLAN = FIXTURES / 'plan.json'
INPUTS = ('game.json', 'definitions.json', 'budget.json')
PINS = Path('data/reference-engines.json')
STAGES = ('production_game_and_replay_ns', 'encode_ns', 'durable_write_ns')
COMPONENTS = ('setup_ns', 'observation_ns', 'replay_build_ns', 'replay_verify_ns')
EXPECTATIONS = ('trace_sha256', 'policy_work_sha256', 'result', 'final_life', 'final_turn',
                'decisions', 'random_outcomes', 'creature_casts', 'targeted_creature_casts',
                'nonempty_blocks')
ENVIRONMENT = {'LC_ALL': 'C', 'TZ': 'UTC'}
REQUIRED_WORK = {
    'input': 'Original asymmetric decks and definitions, exact seed, initial seat and ordered decks',
    'policy': 'GeneralistPolicy with the pinned decision cap and equal work budget per decision for both seats',
    'trace': 'Opening through a rules winner, with exact decisions, observations, state hashes and consumed random tape',
    'recording': 'Complete rules recording with verified replay, canonical pretty JSON, file and directory fsync',
    'timing': 'Equal warmup and sample counts, same CPU and diagnostic/production boundaries',
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def source_identity():
    require(not git('status', '--porcelain'), 'Measurement requires a clean source checkout')
    return {'revision': git('rev-parse', 'HEAD'), 'tree': git('rev-parse', 'HEAD^{tree}'),
            'cargo_lock_sha256': sha(ROOT / 'Cargo.lock')}


@contextmanager
def build_lane():
    lock = Path(git('rev-parse', '--path-format=absolute', '--git-common-dir')) / 'magic-ai-serial-build.lock'
    with lock.open('a') as stream:
        fcntl.flock(stream, fcntl.LOCK_EX)
        yield str(lock)


def hardware(cpu, output):
    host = host_metadata()
    del host['load_average_before']
    cpu_path = Path('/sys/devices/system/cpu') / f'cpu{cpu}'
    governor = cpu_path / 'cpufreq/scaling_governor'
    host.update(cpu=cpu, parent_affinity=sorted(os.sched_getaffinity(0)),
                smt_siblings=(cpu_path / 'topology/thread_siblings_list').read_text().strip(),
                selected_governor=governor.read_text().strip() if governor.exists() else None,
                libc=list(platform.libc_ver()),
                output_filesystem=subprocess.check_output(
                    ['findmnt', '-n', '-o', 'FSTYPE', '-T', str(output)], text=True).strip())
    # Clock frequency and load can vary under a fixed affinity and governor.
    return host


def load_plan(directory):
    plan = load(directory / 'plan.json')
    require(plan['schema'] == 1 and set(plan['input_sha256']) == set(INPUTS)
            and set(plan['expected']) == set(EXPECTATIONS), 'Invalid F01 plan')
    require(plan['input_sha256'] == {name: sha(directory / name) for name in INPUTS},
            'Pinned input digest differs')
    return plan


def verify_preflight(preflight, plan):
    require(all(preflight.get(key) == value for key, value in plan['expected'].items()),
            'Complete-game trace, interaction or policy work differs from the pinned expectation')
    require(preflight['checkpoints'] == preflight['decisions'] + 1, 'Missing checkpoints')


def positive(value):
    return type(value) is int and value > 0


def check_memory(memory):
    require(positive(memory['resident_kib']) and positive(memory['peak_resident_kib'])
            and memory['resident_kib'] <= memory['peak_resident_kib'], 'Invalid process RSS')


def latency(values):
    ordered = sorted(values)
    return {'count': len(ordered), 'median_ns': statistics.median(ordered),
            'p95_ns': ordered[math.ceil(0.95 * len(ordered)) - 1],
            'p99_ns': ordered[math.ceil(0.99 * len(ordered)) - 1],
            'max_ns': ordered[-1]}


def audit_process(directory, identity, binary_sha256, warmup, samples):
    report_path = directory / 'measurements.json'
    report = load(report_path)
    require(report['schema'] == 1 and report['identity'] == identity
            and report['executable_sha256'] == binary_sha256 and report['warmup'] == warmup
            and len(report['samples']) == samples, 'Process identity or configuration differs')
    for key in ('warmed_memory', 'final_memory'):
        check_memory(report[key])
    rows = []
    for index, sample in enumerate(report['samples']):
        game = directory / f'game-{index}.json'
        require(game.stat().st_size == identity['recording_bytes'] and sha(game) == identity['recording_sha256'],
                'Durable recording differs from verified preflight')
        check_memory(sample['production_memory'])
        stages = {key: sample[key] for key in STAGES}
        wall = sample['production_wall_ns']
        require(all(map(positive, stages.values())) and positive(wall) and sum(stages.values()) <= wall,
                'Invalid production stage timings')
        components = sample['components']
        selection, action = components['selection_ns'], components['action_ns']
        require(len(selection) == len(action) == identity['decisions']
                and all(map(positive, selection + action)), 'Incomplete per-decision latencies')
        replay = {key: components[key] for key in COMPONENTS}
        require(all(map(positive, replay.values())), 'Invalid diagnostic stage timings')
        rows.append({**stages, 'production_wall_ns': wall, **replay,
                     'selection_total_ns': sum(selection), 'action_total_ns': sum(action),
                     'decision_latency': latency([s + a for s, a in zip(selection, action)]),
                     'selection_latency': latency(selection), 'action_latency': latency(action),
                     'production_memory': sample['production_memory']})
    return {'measurements_sha256': sha(report_path), 'warmed_memory': report['warmed_memory'],
            'final_memory': report['final_memory'], 'samples': rows,
            'durable_recording_bytes': samples * identity['recording_bytes']}


def equivalence(reference):
    return {
        'required_work': REQUIRED_WORK,
        'rust_repeats': 'Passed pinned preflight, exact recording and per-decision work checks',
        'comparison_eligible': False,
        'references': {
            engine: {
                'source_revision': reference[engine]['revision'],
                'status': 'unavailable',
                'input': 'No F01 original-definition adapter',
                'policy': 'Scripted scenario adapters have no equivalent bounded policy or actor prompts',
                'trace': 'Scenario projections lack complete seeded opening-to-result checkpoint traces',
                'recording': 'Projection output lacks the required full verified recording and durable write',
                'timing': 'Warm adapter batch boundaries differ from complete-game boundaries',
            }
            for engine in ('forge', 'xmage')
        },
    }


def run_logged(command, output, environment):
    start = perf_counter_ns()
    with output.open('xb') as stream:
        subprocess.run(command, cwd=ROOT, env=environment, stdin=subprocess.DEVNULL,
                       stdout=stream, stderr=subprocess.STDOUT, check=True)
    return {'argv': command, 'wall_ns': perf_counter_ns() - start, 'log_sha256': sha(output)}


def instant():
    return datetime.now(timezone.utc).isoformat(timespec='seconds')


def run(output, cpu, processes, warmup, samples):
    require(cpu in os.sched_getaffinity(0), 'Requested CPU is outside the available affinity')
    require(2 <= processes <= 20 and 1 <= warmup <= 100 and 1 <= samples <= 100,
            'Use 2..20 processes and 1..100 warmups/samples')
    with build_lane() as lock:
        source = source_identity()
        output.mkdir(parents=True)
        inputs = output / 'inputs'
        shutil.copytree(ROOT / FIXTURES, inputs)
        pins = output / 'reference-engines.json'
        shutil.copyfile(ROOT / PINS, pins)
        plan = load_plan(inputs)
        env = {**ENVIRONMENT, 'PATH': os.environ['PATH'], 'HOME': str(Path.home()), 'CARGO_BUILD_JOBS': '1'}
        command = ['cargo', 'build', '--locked', '--offline', '--release', '--target-dir',
                   str(output / 'target'), '-p', 'mtg-runner', '--example', 'profile_complete']
        build = run_logged(command, output / 'build.log', env)
        binary = output / 'target/release/examples/profile_complete'
        build.update(executable_sha256=sha(binary),
                     cargo=subprocess.check_output(['cargo', '-V'], env=env, cwd=ROOT, text=True).strip(),
                     rustc=subprocess.check_output(['rustc', '-Vv'], env=env, cwd=ROOT, text=True).splitlines())
        system = hardware(cpu, output)
        taskset = shutil.which('taskset')
        require(taskset, 'taskset is required to pin the profiler CPU')
        prefix = [taskset, '-c', str(cpu), str(binary)]
        preflight_file = output / 'preflight.json'
        preflight = run_logged([*prefix, 'preflight', str(inputs)], preflight_file, ENVIRONMENT)
        identity = load(preflight_file)
        verify_preflight(identity, plan)
        runs = []
        for index in range(processes):
            print(f'Measuring warm process {index + 1}/{processes}', flush=True)
            directory = output / f'process-{index}'
            command = [*prefix, 'measure', str(inputs), str(preflight_file), str(warmup), str(samples), str(directory)]
            started, load_before = instant(), list(os.getloadavg())
            invocation = run_logged(command, output / f'process-{index}.log', ENVIRONMENT)
            runs.append({'process': index, 'started_utc': started, 'finished_utc': instant(),
                         'load_before': load_before, 'load_after': list(os.getloadavg()), **invocation,
                         **audit_process(directory, identity, build['executable_sha256'], warmup, samples)})
        require(source == source_identity() and sha(binary) == build['executable_sha256'],
                'Source or build identity changed during the benchmark')
        require(plan == load_plan(inputs) and sha(preflight_file) == preflight['log_sha256']
                and sha(ROOT / PLAN) == sha(inputs / 'plan.json') and sha(pins) == sha(ROOT / PINS),
                'Inputs changed during the benchmark')
        require(system == hardware(cpu, output), 'Host configuration changed during the benchmark')
        atomic_json(output / 'receipt.json', {
            'schema': 1, 'source': source, 'build': build, 'system': system, 'build_lock': lock,
            'runtime_environment': ENVIRONMENT, 'build_jobs': 1,
            'configuration': {'processes': processes, 'warmup_per_process': warmup, 'samples_per_process': samples},
            'plan': plan, 'plan_sha256': sha(inputs / 'plan.json'),
            'reference_pins_sha256': sha(pins),
            'preflight': {**preflight, 'identity': identity},
            'equivalence': equivalence(load(pins)), 'runs': runs,
            'total_durable_recording_bytes': sum(row['durable_recording_bytes'] for row in runs),
        })
    print(output / 'receipt.json')


def verify(output):
    receipt = load(output / 'receipt.json')
    inputs = output / 'inputs'
    plan = load_plan(inputs)
    require(receipt['schema'] == 1 and receipt['plan'] == plan
            and sha(inputs / 'plan.json') == receipt['plan_sha256'], 'Archived plan differs')
    binary = output / 'target/release/examples/profile_complete'
    build = receipt['build']
    require(sha(binary) == build['executable_sha256'] and sha(output / 'build.log') == build['log_sha256'],
            'Archived build differs')
    preflight = output / 'preflight.json'
    identity = load(preflight)
    require(identity == receipt['preflight']['identity']
            and sha(preflight) == receipt['preflight']['log_sha256'], 'Archived preflight differs')
    verify_preflight(identity, plan)
    pins = output / 'reference-engines.json'
    require(sha(pins) == receipt['reference_pins_sha256']
            and equivalence(load(pins)) == receipt['equivalence'], 'Archived reference disposition differs')
    config = receipt['configuration']
    processes, warmup, samples = (config[key] for key in ('processes', 'warmup_per_process', 'samples_per_process'))
    require(2 <= processes <= 20 and 1 <= warmup <= 100 and 1 <= samples <= 100
            and len(receipt['runs']) == processes, 'Archived process coverage differs')
    total_bytes = 0
    for index, run in enumerate(receipt['runs']):
        require(run['process'] == index and sha(output / f'process-{index}.log') == run['log_sha256'],
                'Archived process or log differs')
        audited = audit_process(output / f'process-{index}', identity, build['executable_sha256'], warmup, samples)
        require(all(run[key] == value for key, value in audited.items()), 'Archived sample summary differs')
        total_bytes += audited['durable_recording_bytes']
    require(total_bytes == receipt['total_durable_recording_bytes'], 'Archived output volume differs')
    print(f'Verified {processes} warm processes and {processes * samples} durable recordings')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='New ignored or external artifact directory')
    parser.add_argument('--cpu', type=int, help='Allowed logical CPU for all benchmark processes')
    parser.add_argument('--verify', action='store_true', help='Audit an existing output directory without executing it')
    parser.add_argument('--processes', type=int, default=3)
    parser.add_argument('--warmup', type=int, default=3)
    parser.add_argument('--samples', type=int, default=5)
    args = parser.parse_args()
    if args.verify:
        verify(args.output.resolve())
    else:
        if args.cpu is None:
            parser.error('--cpu is required for measurement')
        run(args.output.resolve(), args.cpu, args.processes, args.warmup, args.samples)
