"""Fresh bounded mirror regressions; never read or reseal historical results.

All builds are serial. Native source inputs are read-only and inventoried before
each attempt. Rust uses a frozen runner and verifies ordinary two-view records.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import xml.etree.ElementTree as ET

from compare_damage_scenarios import ROOT, sha, normalize, differences
from prepare_r01_native import inventory, check_snapshot, save
from run_m02_native import HISTORY, prepare as prepare_native
from verify_m01_native import require, pristine_archive

BASE = ROOT / 'artifacts/m06-integration/mirrors'
CLASSES = {f: 'MagicAi' + f.title() + 'AdapterTest'
           for f in ('control', 'talent', 'cutter')}


def read(p):
    return json.loads(p.read_text())


def prepare():
    prepare_native(BASE)
    for family, name in CLASSES.items():
        adapter = ROOT / 'tools/adapters/xmage' / (name + '.java')
        target = BASE / 'xmage/Mage.Tests/src/test/java/org/mage/test/magicai' / adapter.name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(adapter, target)
    for name in inventory(BASE / 'xmage'):
        p = BASE / 'xmage' / name
        p.chmod(p.stat().st_mode & ~0o222)


def native(family):
    name = CLASSES[family]
    out = BASE / 'runs' / family
    out.mkdir(parents=True, exist_ok=False)
    source = BASE / 'xmage'
    shutil.copytree(ROOT / 'fixtures' / family, out / 'inputs')
    files = inventory(source)
    files = {k: v for k, v in files.items()
             if not k.startswith(('Mage.Tests/db/', 'Mage.Tests/magetest'))}
    save(out / 'sources.json', files)
    deps = {str(p.relative_to(BASE)): sha(p) for p in (BASE / 'm2').rglob('*')
            if p.suffix in ('.jar', '.pom')}
    save(out / 'dependencies.json', deps)
    maven = HISTORY / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'
    toolchain = {str(Path(shutil.which(n)).resolve()): sha(Path(shutil.which(n)))
                 for n in ('java', 'javac')}
    toolchain[str(maven)] = sha(maven)
    save(out / 'toolchain.json', toolchain)
    command = [str(maven), '-B', '-ntp', '-o', '-Dmaven.repo.local=' + str(BASE / 'm2'),
               '-pl', 'Mage.Tests', '-am', '-Dtest=' + name,
               '-Dsurefire.failIfNoSpecifiedTests=false', '-Djava.awt.headless=true',
               '-Dmagicai.scenarios=' + str(out / 'inputs'),
               '-Dmagicai.output=' + str(out / 'results'), 'test']
    inputs = {p.name: sha(p) for p in (out / 'inputs').glob('*.json')}
    context = dict(command=command, cwd=str(source), started_at=time.time(), inputs=inputs,
                   pin=read(BASE / 'preparation.json')['xmage'],
                   source_manifest_sha256=sha(out / 'sources.json'),
                   dependency_manifest_sha256=sha(out / 'dependencies.json'),
                   toolchain_manifest_sha256=sha(out / 'toolchain.json'))
    save(out / 'context.json', context)
    env = {k: v for k, v in os.environ.items()
           if k not in ('DISPLAY', 'WAYLAND_DISPLAY', 'WAYLAND_SOCKET')}
    env.update(MAVEN_OPTS='-Xmx4g -Djava.awt.headless=true', QT_QPA_PLATFORM='offscreen')
    with (out / 'maven.log').open('x') as log:
        result = subprocess.run(command, cwd=source, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
    report = source / 'Mage.Tests/target/surefire-reports' / ('TEST-org.mage.test.magicai.' + name + '.xml')
    if report.exists() and report.stat().st_mtime >= context['started_at'] - 2:
        shutil.copy2(report, out / 'junit.xml')
    # Retain every compiled class after every attempt, including a failed attempt.
    classes = {}
    for p in source.rglob('*.class'):
        target = out / 'compiled' / p.relative_to(source)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(p, target)
        target.chmod(0o444)
        classes[str(p.relative_to(source))] = sha(target)
    save(out / 'receipt.json', dict(exit_code=result.returncode, finished_at=time.time(),
         sources_unchanged=check_snapshot(source, files), log_sha256=sha(out / 'maven.log'),
         junit_sha256=sha(out / 'junit.xml') if (out / 'junit.xml').exists() else None,
         compiled=classes, results={p.name: sha(p) for p in (out / 'results').glob('*.json')}))
    print(json.dumps(dict(family=family, exit_code=result.returncode)), flush=True)
    return result.returncode


def rust():
    execution = ROOT / 'artifacts/m06-integration/runner-v11'
    receipt = read(execution / 'receipt.json')
    require(receipt['exit_code'] == 0, 'runner build failed')
    runner = execution / 'binaries/debug/mtg-runner'
    require(sha(runner) == receipt['binaries'][str(runner.relative_to(ROOT))], 'runner drift')
    out = BASE / 'rust-v11'
    out.mkdir(exist_ok=False)
    context = dict(runner_sha256=sha(runner), build_receipt_sha256=sha(execution / 'receipt.json'),
                   started_at=time.time(), commands=[])
    save(out / 'context.json', context)
    results = {}
    with (out / 'execution.jsonl').open('x') as log:
        for family in CLASSES:
            destination = out / family
            destination.mkdir()
            for case in sorted((ROOT / 'fixtures' / family).glob('*.json')):
                record = destination / case.name
                for args in [('rules-scenario', str(case), str(record)), ('rules-verify', str(record))]:
                    command = [str(runner), *args]
                    r = subprocess.run(command, cwd=ROOT, text=True, capture_output=True)
                    log.write(json.dumps(dict(command=command, exit_code=r.returncode,
                                               stdout=r.stdout, stderr=r.stderr)) + '\n')
                    log.flush()
                    require(r.returncode == 0, 'Rust scenario/replay failed: ' + case.name)
                results[family + '/' + case.name] = dict(input_sha256=sha(case), recording_sha256=sha(record))
    save(out / 'receipt.json', dict(finished_at=time.time(), execution_sha256=sha(out / 'execution.jsonl'), results=results))


def verify():
    for pin in read(BASE / 'oracle/pins.json'):
        require('error' not in pin and sha(BASE / 'oracle' / pin['file']) == pin['sha256'], 'Oracle source drift/failure')
    out = BASE / 'rust-v11'
    r = read(out / 'receipt.json')
    context = read(out / 'context.json')
    build = ROOT / 'artifacts/m06-integration/runner-v11'
    require(sha(build / 'receipt.json') == context['build_receipt_sha256'], 'Rust build binding')
    require(sha(build / 'binaries/debug/mtg-runner') == context['runner_sha256'], 'Rust executable drift')
    require(sha(out / 'execution.jsonl') == r['execution_sha256'], 'Rust execution log drift')
    for p, digest in read(build / 'sources.json').items():
        if p.endswith(('.rs', '.toml')) or p == 'Cargo.lock':
            require(sha(ROOT / p) == digest, 'current Rust source drift: ' + p)
    executions = [json.loads(line) for line in (out / 'execution.jsonl').read_text().splitlines()]
    require(len(executions) == 2 * len(r['results']) and all(e['exit_code'] == 0 for e in executions), 'incomplete Rust execution')
    rows = []
    for family, name in CLASSES.items():
        native_out = BASE / 'runs' / family
        receipt = read(native_out / 'receipt.json')
        ctx = read(native_out / 'context.json')
        require(receipt['exit_code'] == 0 and receipt['sources_unchanged'], 'native execution failed')
        require(sha(native_out / 'maven.log') == receipt['log_sha256'], 'native log drift')
        require(sha(native_out / 'junit.xml') == receipt['junit_sha256'], 'native JUnit drift')
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}
        require(inputs == ctx['inputs'] and set(inputs) == set(receipt['results']), 'native coverage')
        suite = ET.parse(native_out / 'junit.xml').getroot()
        require({k: int(suite.attrib[k]) for k in ('tests', 'errors', 'failures', 'skipped')} ==
                dict(tests=len(inputs), errors=0, failures=0, skipped=0), 'native JUnit outcomes')
        require(len(suite.findall('testcase')) == len(inputs) and all(
            c.attrib['classname'] == 'org.mage.test.magicai.' + name
            and not any(c.find(tag) is not None for tag in ('failure', 'error', 'skipped'))
            for c in suite.findall('testcase')), 'native class/case identity')
        require(ctx['pin'] == read(BASE / 'preparation.json')['xmage']
                and ctx['pin']['revision'] == read(ROOT / 'data/reference-engines.json')['xmage']['revision'], 'native pin')
        require(sha(native_out / 'sources.json') == ctx['source_manifest_sha256'], 'native source manifest')
        files = read(native_out / 'sources.json')
        require(check_snapshot(BASE / 'xmage', files), 'native source drift')
        pristine_archive(BASE, 'xmage', files, ctx['pin'])
        for class_name in CLASSES.values():
            adapter = ROOT / 'tools/adapters/xmage' / (class_name + '.java')
            require(files['Mage.Tests/src/test/java/org/mage/test/magicai/' + adapter.name] == sha(adapter), 'adapter binding')
        for manifest, field in [('dependencies', 'dependency'), ('toolchain', 'toolchain')]:
            require(sha(native_out / (manifest + '.json')) == ctx[field + '_manifest_sha256'], 'manifest drift')
            for p, digest in read(native_out / (manifest + '.json')).items():
                require(sha(BASE / p if manifest == 'dependencies' else Path(p)) == digest, 'tool/dependency drift')
        require(receipt['compiled'] and any(p.endswith('/' + name + '.class') for p in receipt['compiled']), 'native executable missing')
        require(all(sha(native_out / 'compiled' / p) == digest for p, digest in receipt['compiled'].items()), 'native executable drift')
        for filename, digest in inputs.items():
            require(sha(native_out / 'inputs' / filename) == digest, 'native input drift')
            require(sha(native_out / 'results' / filename) == receipt['results'][filename], 'native result drift')
            entry = r['results'][family + '/' + filename]
            record_path = out / family / filename
            require(entry == dict(input_sha256=digest, recording_sha256=sha(record_path)), 'Rust recording drift')
            record = read(record_path)
            # The decoder materializes serde defaults absent in the exact fixture.
            # The successful rules-scenario command binds the fixture bytes; do
            # not pretend a raw JSON/default-expanded representation is equal.
            require(record['schema'] == 43 and record['case']['name'] == read(ROOT / 'fixtures' / family / filename)['name'], 'record case/schema binding')
            require(all(len(c['observations']) == 2 for c in record['checkpoints']), 'missing observation')
            delta = differences(normalize(record, family), read(native_out / 'results' / filename))
            require(not delta, family + '/' + filename + ': ' + str(delta[:10]))
            rows.append(dict(family=family, case=filename, equal=True,
                             native_receipt_sha256=sha(native_out / 'receipt.json'), **entry))
    return dict(cases=rows, qualification_credit=0,
                scope='Existing bounded real-card projections and intermediate callbacks; not full lifecycle/original closure')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('prepare', 'native', 'rust', 'verify'))
    parser.add_argument('--family', choices=CLASSES)
    args = parser.parse_args()
    if args.action == 'prepare':
        prepare()
    elif args.action == 'native':
        raise SystemExit(native(args.family))
    elif args.action == 'rust':
        rust()
    else:
        save(BASE / 'comparison-v11.json', verify())
