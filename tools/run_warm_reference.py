#!/usr/bin/env python3
"""Warm, receipt-bound Java adapter timings over existing shared scenarios.

These include native test setup, scripted rules, assertions and projection I/O.
They are not pure rules-engine costs and cannot establish a Rust speedup ratio.
"""
import argparse
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import xml.etree.ElementTree as ET

from compare_damage_scenarios import ROOT, reference_results, sha
from normalize_oracle import atomic_json

FAMILIES = ('damage', 'combat', 'counter', 'fetch', 'lands', 'removal', 'daze', 'force',
            'surveil', 'channeler', 'heat', 'bauble', 'lessons', 'cutter', 'talent',
            'cantrips', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas')
NAMES = {family: 'MagicAi' + {'lessons': 'Lesson', 'lands': 'Land', 'cantrips': 'Cantrip',
                            'modals': 'Modal'}.get(family, family.title()) + 'AdapterTest'
         for family in FAMILIES}


def host_metadata():
    cpu = Path('/proc/cpuinfo').read_text()
    memory = Path('/proc/meminfo').read_text()
    return {'platform': platform.platform(), 'machine': platform.machine(),
            'logical_cpus': os.cpu_count(),
            'cpu_model': next((line.split(':', 1)[1].strip() for line in cpu.splitlines() if line.startswith('model name')), None),
            'memory_total': next(line for line in memory.splitlines() if line.startswith('MemTotal:')),
            'load_average_before': list(os.getloadavg()),
            'cpu_governors': sorted({p.read_text().strip() for p in Path('/sys/devices/system/cpu').glob('cpu*/cpufreq/scaling_governor')})}


def run(engine, families, output, warmup, samples):
    if not families or len(set(families)) != len(families) or any(f not in FAMILIES for f in families):
        raise ValueError('Unique supported scenario families required')
    if not 1 <= warmup <= 10000 or not 1 <= samples <= 10000:
        raise ValueError('Positive bounded warmup/sample counts required')
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if (output / 'measurements.json').exists():
        raise ValueError('Refusing to overwrite completed measurements')
    repo = ROOT / '.tmp/references' / engine
    pin = json.loads((ROOT / 'data/reference-engines.json').read_text())[engine]['revision']
    def check_revision():
        if subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() != pin:
            raise ValueError('Wrong reference revision')
        if subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo, text=True).strip():
            raise ValueError('Modified tracked reference sources')
    check_revision()
    module, package = ('Mage.Tests', 'org.mage.test.magicai') if engine == 'xmage' else ('forge-gui-desktop', 'forge.ai.simulation')
    target_dir = repo / module / 'src/test/java' / package.replace('.', '/')
    target_dir.mkdir(parents=True, exist_ok=True)
    proof, plan_rows = {}, []
    for family in families:
        fixtures = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
        inputs = {p.name: sha(p) for p in sorted(fixtures.glob('*.json'))}
        _, receipt_hash = reference_results(ROOT, engine, inputs, family)
        adapter = ROOT / 'tools/adapters' / engine / (NAMES[family] + '.java')
        target = target_dir / adapter.name
        if target.exists() and target.read_bytes() != adapter.read_bytes():
            raise ValueError('Changed installed correctness adapter: ' + str(target))
        shutil.copyfile(adapter, target)
        expected = ROOT / 'artifacts/differential'
        if family != 'damage':
            expected /= family
        expected /= engine
        proof[family] = {'inputs': inputs, 'receipt_sha256': receipt_hash, 'adapter_sha256': sha(adapter)}
        plan_rows.append({'family': family, 'scenarios': str(fixtures), 'expected': str(expected),
                          'output': str(output / 'projections' / family), 'adapter_class': package + '.' + NAMES[family]})
    wrapper = ROOT / 'tools/adapters' / engine / 'MagicAiWarmBenchmarkTest.java'
    target = target_dir / wrapper.name
    previous = output / 'receipt.json'
    if target.exists() and target.read_bytes() != wrapper.read_bytes():
        if not previous.exists() or sha(target) != json.loads(previous.read_text())['wrapper_sha256']:
            raise ValueError('Conflicting benchmark wrapper in reference checkout')
    shutil.copyfile(wrapper, target)
    plan = {'warmup': warmup, 'samples': samples, 'families': plan_rows, 'report': str(output / 'measurements.json')}
    atomic_json(output / 'plan.json', plan)
    command = [str(ROOT / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B', '-ntp',
               '-f', str(repo / 'pom.xml'), '-Dmaven.repo.local=' + str(ROOT / '.tmp/m2'),
               '-pl', module, '-am', '-Dtest=MagicAiWarmBenchmarkTest', '-Dsurefire.failIfNoSpecifiedTests=false',
               '-Djava.awt.headless=true', '-Dmagicai.benchmark.plan=' + str(output / 'plan.json'), 'test']
    receipt = {'schema': 1, 'engine': engine, 'revision': pin, 'command': command,
               'scope': 'Warm adapter end-to-end batches; setup, native scripted execution, assertions and projection I/O included. '
                        'No JVM/Maven startup, no built-in bot comparison, no cross-engine speedup claim.',
               'wrapper_sha256': sha(wrapper), 'driver_sha256': sha(Path(__file__)), 'plan_sha256': sha(output / 'plan.json'),
               'correctness_evidence': proof, 'host': host_metadata(), 'exit_code': None}
    atomic_json(previous, receipt)
    with (output / 'execution.log').open('w') as stream:
        result = subprocess.run(command, cwd=repo, env={**os.environ, 'MAVEN_OPTS': '-Xmx4g'}, stdout=stream, stderr=subprocess.STDOUT)
    receipt.update(exit_code=result.returncode, log_sha256=sha(output / 'execution.log'), load_average_after=list(os.getloadavg()))
    atomic_json(previous, receipt)
    if result.returncode:
        return result.returncode
    report = repo / module / 'target/surefire-reports' / ('TEST-' + package + '.MagicAiWarmBenchmarkTest.xml')
    xml = ET.parse(report).getroot()
    counts = {k: int(xml.attrib[k]) for k in ('tests', 'errors', 'failures', 'skipped')}
    if counts != {'tests': 1, 'errors': 0, 'failures': 0, 'skipped': 0}:
        raise ValueError('Incomplete warm benchmark execution')
    check_revision()
    measurements = json.loads((output / 'measurements.json').read_text())
    if measurements['warmup'] != warmup or measurements['samples_per_family'] != samples or measurements['engine'] != engine:
        raise ValueError('Benchmark configuration mismatch')
    if [r['family'] for r in measurements['rows']] != families:
        raise ValueError('Benchmark family coverage mismatch')
    for row in measurements['rows']:
        family = row['family']
        fixtures = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
        inputs = {p.name: sha(p) for p in sorted(fixtures.glob('*.json'))}
        _, digest = reference_results(ROOT, engine, inputs, family)
        if inputs != proof[family]['inputs'] or digest != proof[family]['receipt_sha256']:
            raise ValueError('Correctness evidence changed during benchmark')
        if len(row['samples']) != samples or row['scenarios'] != len(inputs) or any(
                s['adapter_batch_ns'] <= 0 or s['scenario_count'] != len(inputs) for s in row['samples']):
            raise ValueError('Incomplete timing samples')
    shutil.copyfile(report, output / 'test-report.xml')
    receipt.update(junit=counts, measurements_sha256=sha(output / 'measurements.json'), report_sha256=sha(output / 'test-report.xml'))
    atomic_json(previous, receipt)
    print(json.dumps({'engine': engine, 'families': len(families), 'scenarios': sum(r['scenarios'] for r in measurements['rows']),
                      'warmup': warmup, 'samples': samples}))
    return 0


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('engine', choices=['xmage', 'forge'])
    parser.add_argument('--families', nargs='+', choices=FAMILIES, default=list(FAMILIES))
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--warmup', type=int, default=3)
    parser.add_argument('--samples', type=int, default=5)
    args = parser.parse_args()
    raise SystemExit(run(args.engine, args.families, args.output, args.warmup, args.samples))
