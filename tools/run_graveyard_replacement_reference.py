"""Run one immutable native GraveyardReplacement attempt without editing native engine sources."""
import argparse
import json
import os
import shutil
import subprocess
import time
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha


def save(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')


def run(engine, attempt):
    if not attempt.isalnum(): raise ValueError('Use an alphanumeric attempt label')
    repo = ROOT / '.tmp/references' / engine
    pin = json.loads((ROOT / 'data/reference-engines.json').read_text())[engine]['revision']
    def clean():
        assert subprocess.check_output(['git','rev-parse','HEAD'], cwd=repo, text=True).strip() == pin
        assert not subprocess.check_output(['git','diff','--name-only','HEAD'], cwd=repo, text=True).strip()
    clean()
    output = ROOT / 'artifacts/graveyard-replacements-native' / engine / attempt
    output.mkdir(parents=True, exist_ok=False)
    name = 'MagicAiGraveyardReplacementAdapterTest'
    module, package = ('Mage.Tests','org.mage.test.magicai') if engine == 'xmage' else ('forge-gui-desktop','forge.ai.simulation')
    adapter = ROOT / 'tools/adapters' / engine / (name + '.java')
    target = repo / module / 'src/test/java' / package.replace('.','/') / adapter.name
    if target.exists() and sha(target) != sha(adapter):
        previous = [json.loads(p.read_text()) for p in output.parent.glob('*/run-context.json')]
        assert any(row['adapter_sha256'] == sha(target) for row in previous), 'Unknown installed adapter'
    archived = output / adapter.name
    shutil.copy2(adapter, archived)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(adapter, target)
    inputs = {p.name:sha(p) for p in sorted((ROOT / 'fixtures/graveyard-replacements-native').glob('*.json'))}
    assert len(inputs) == 10
    command = [str(ROOT / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B','-ntp',
               '-Dmaven.repo.local=' + str(ROOT / '.tmp/m2'), '-pl',module,'-am','-Dtest=' + name,
               '-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true',
               '-Dmagicai.scenarios=' + str(ROOT / 'fixtures/graveyard-replacements-native'), '-Dmagicai.output=' + str(output / 'results'), 'test']
    started = time.time()
    context = {'engine':engine,'revision':pin,'adapter_sha256':sha(adapter), 'inputs':inputs,
               'command':command, 'started_unix':started}
    save(output / 'run-context.json', context)
    with (output / 'maven.log').open('x') as log:
        result = subprocess.run(command, cwd=repo, env={**os.environ,'MAVEN_OPTS':'-Xmx4g'}, stdout=log, stderr=subprocess.STDOUT)
    clean()
    assert sha(adapter) == sha(archived) == sha(target)
    assert inputs == {p.name:sha(p) for p in (ROOT / 'fixtures/graveyard-replacements-native').glob('*.json')}
    receipt = {**context,'exit_code':result.returncode,'log_sha256':sha(output / 'maven.log'), 'results':{}}
    report = repo / module / 'target/surefire-reports' / ('TEST-' + package + '.' + name + '.xml')
    if report.exists() and report.stat().st_mtime >= started - 2:
        shutil.copy2(report, output / 'junit.xml')
        receipt['report_sha256'] = sha(output / 'junit.xml')
        suite = ET.parse(report).getroot()
        receipt['junit'] = {k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')}
    for p in sorted((output / 'results').glob('*.json')):
        receipt['results'][p.name] = sha(p)
    save(output / 'receipt.json', receipt)
    if result.returncode == 0:
        assert receipt['junit'] == dict(tests=10,failures=0,errors=0,skipped=0)
        assert set(receipt['results']) == set(inputs)
    print(json.dumps({'engine':engine,'attempt':attempt,'exit_code':result.returncode,'junit':receipt.get('junit')}))
    return result.returncode

if __name__ == '__main__':
    parser=argparse.ArgumentParser();parser.add_argument('engine',choices=('xmage','forge'));parser.add_argument('attempt')
    args=parser.parse_args();raise SystemExit(run(args.engine,args.attempt))
