"""Ticket-local pristine references and serial native runs. prepare never compiles.
run requires explicit --build-slot-granted, supplied only after owner grants slot.
"""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import time
import xml.etree.ElementTree as ET
from r02_provenance import environment, freeze, verify
from r02 import ROOT, CASES, ENGINES, inputs, read, require, save, sha
from prepare_r01_native import inventory, check_snapshot

HISTORY = Path('/home/aron/Projects/Magic_AI')
NAME = 'MagicAiR02MireAdapterTest'
SPECS = {'xmage': ('Mage.Tests', 'org.mage.test.magicai'), 'forge': ('forge-gui-desktop', 'forge.ai.simulation')}


def prepare(output):
    output.mkdir(parents=True, exist_ok=False)
    pins = read(ROOT/'data/reference-engines.json')
    prep = {'inputs': inputs(), 'pins': pins, 'sources': {}}
    for engine in ENGINES:
        source = output/engine; source.mkdir()
        archive = output/(engine+'.tar')
        subprocess.run(['git', 'archive', '--format=tar', '--output='+str(archive), pins[engine]['revision']],
                       cwd=HISTORY/'.tmp/references'/engine, check=True)
        with tarfile.open(archive) as tar: tar.extractall(source, filter='data')
        module, package = SPECS[engine]
        adapter = ROOT/'tools/r02-adapters'/engine/(NAME+'.java')
        target = source/module/'src/test/java'/package.replace('.', '/')/adapter.name
        target.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(adapter, target)
        prep['sources'][engine] = {'files': inventory(source), 'archive_sha256': sha(archive)}
    shutil.copytree(ROOT/'fixtures/r02', output/'inputs')
    save(output/'preparation.json', prep)


def run(base, engine, attempt, granted):
    require(granted, 'M01 owns BUILD; explicit slot grant required')
    prep = read(base/'preparation.json'); require(prep['inputs'] == inputs(), 'stale preparation')
    source = base/engine
    require(check_snapshot(source, prep['sources'][engine]['files']), 'source drift')
    out = base/'runs'/engine/attempt; out.mkdir(parents=True, exist_ok=False)
    # Every attempt copies the cache and inputs, preserving all failed outputs.
    subprocess.run(['cp', '-a', '--reflink=auto', str(HISTORY/'.tmp/m2'), str(out/'m2')], check=True)
    shutil.copytree(base/'inputs', out/'inputs')
    require({p.name: sha(p) for p in (out/'inputs').glob('*.json')} ==
            {p.name: sha(p) for p in (ROOT/'fixtures/r02').glob('*.json')}, 'input drift')
    module, package = SPECS[engine]
    command = [str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B', '-ntp',
               '-Dmaven.repo.local='+str(out/'m2'), '-pl', module, '-am', '-Dtest='+NAME,
               '-Dsurefire.failIfNoSpecifiedTests=false', '-Djava.awt.headless=true',
               '-Dmagicai.scenarios='+str(out/'inputs'), '-Dmagicai.output='+str(out/'results'), 'test']
    context = {'inputs': inputs(), 'engine': engine, 'preparation_sha256': sha(base/'preparation.json'),
               'command': command, 'cwd': str(source), 'revision': prep['pins'][engine]['revision']}
    save(out/'context.json', context); started = time.time()
    with (out/'maven.log').open('x') as log:
        r = subprocess.run(command, cwd=source, env=environment(), stdout=log, stderr=subprocess.STDOUT)
    report = source/module/'target/surefire-reports'/('TEST-'+package+'.'+NAME+'.xml')
    if report.exists() and report.stat().st_mtime >= started:
        shutil.copy2(report, out/'junit.xml')
    compiled = freeze(source,out)
    files = {str(p.relative_to(out)): sha(p) for p in out.rglob('*') if p.is_file() and not {'m2','compiled'} & set(p.relative_to(out).parts)}
    save(out/'receipt.json', {**context, 'exit_code': r.returncode, 'files': files,
                             'compiled':compiled, 'source_unchanged': check_snapshot(source, prep['sources'][engine]['files'])})
    return r.returncode


def validate_native(out, engine):
    receipt = read(out/'receipt.json'); context = read(out/'context.json')
    require(all(receipt.get(k) == v for k,v in context.items()), 'context drift')
    require(receipt['inputs'] == inputs() and receipt['engine'] == engine, 'stale native receipt')
    require(receipt['exit_code'] == 0 and receipt['source_unchanged'] is True, 'failed/changed native run')
    base = out.parents[2]; prep = read(base/'preparation.json')
    require(sha(base/'preparation.json') == receipt['preparation_sha256'], 'preparation tampered')
    require(prep['pins'] == read(ROOT/'data/reference-engines.json'), 'pin drift')
    require(check_snapshot(base/engine, prep['sources'][engine]['files']), 'source tampered')
    verify(out,receipt['compiled'])
    for name, digest in receipt['files'].items():
        require(sha(out/name) == digest, 'native evidence tampered: '+name)
    required = {'context.json', 'maven.log', 'junit.xml'} | {'results/'+n+'.json' for n in CASES} | {'inputs/'+n+'.json' for n in CASES}
    require(set(receipt['files']) == required, 'missing/extra native evidence')
    suite = ET.parse(out/'junit.xml').getroot()
    require(int(suite.attrib['tests']) == 2 and all(int(suite.attrib.get(k, 0)) == 0 for k in ('failures','errors','skipped')), 'JUnit disposition')
    for name in CASES:
        require(read(out/'inputs'/(name+'.json')) == read(ROOT/'fixtures/r02'/(name+'.json')), 'wrong native input')
    return {name: read(out/'results'/(name+'.json')) for name in CASES}


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__); sub = p.add_subparsers(dest='action', required=True)
    a = sub.add_parser('prepare'); a.add_argument('output', type=Path)
    a = sub.add_parser('run'); a.add_argument('base', type=Path); a.add_argument('engine', choices=ENGINES); a.add_argument('attempt'); a.add_argument('--build-slot-granted', action='store_true')
    args = p.parse_args()
    if args.action == 'prepare': prepare(args.output.resolve())
    else: raise SystemExit(run(args.base.resolve(), args.engine, args.attempt, args.build_slot_granted))
