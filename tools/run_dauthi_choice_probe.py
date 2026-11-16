"""Run the pinned XMage chooser boundary using its ordinary test-player skip command."""
import json
import os
import shutil
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def main(attempt):
    assert attempt.isalnum()
    out = ROOT / 'artifacts/dauthi-choice-probe/xmage' / attempt
    out.mkdir(parents=True, exist_ok=False)
    repo = ROOT / '.tmp/references/xmage'
    pin = json.loads((ROOT / 'data/reference-engines.json').read_text())['xmage']['revision']
    def clean():
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pin
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
    clean()
    name = 'MagicAiDauthiChoiceProbeTest'
    adapter = ROOT / 'tools/adapters/xmage' / (name + '.java')
    target = repo / 'Mage.Tests/src/test/java/org/mage/test/magicai' / adapter.name
    if target.exists() and sha(target) != sha(adapter):
        previous = [json.loads(p.read_text()) for p in out.parent.glob('*/run-context.json')]
        assert any(r['adapter_sha256'] == sha(target) for r in previous)
    shutil.copy2(adapter, out / adapter.name)
    shutil.copy2(adapter, target)
    command = [str(ROOT / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B', '-ntp',
               '-Dmaven.repo.local=' + str(ROOT / '.tmp/m2'), '-pl', 'Mage.Tests', '-am', '-Dtest=' + name,
               '-Dsurefire.failIfNoSpecifiedTests=false', '-Djava.awt.headless=true',
               '-Dmagicai.output=' + str(out / 'results'), 'test']
    started = time.time()
    context = {'engine': 'xmage', 'revision': pin, 'adapter_sha256': sha(adapter), 'command': command,
               'started_unix': started, 'scope': __doc__.strip(),
               'expected_tests': ['nativeChoiceBoundary[skip=false]', 'nativeChoiceBoundary[skip=true]']}
    save(out / 'run-context.json', context)
    with (out / 'maven.log').open('x') as log:
        run = subprocess.run(command, cwd=repo, env={**os.environ, 'MAVEN_OPTS': '-Xmx4g'}, stdout=log, stderr=subprocess.STDOUT)
    clean()
    assert sha(adapter) == sha(target) == sha(out / adapter.name)
    receipt = {**context, 'exit_code': run.returncode, 'log_sha256': sha(out / 'maven.log'), 'results': {}}
    report = repo / 'Mage.Tests/target/surefire-reports' / ('TEST-org.mage.test.magicai.' + name + '.xml')
    if report.exists() and report.stat().st_mtime >= started - 2:
        shutil.copy2(report, out / 'junit.xml')
        xml = ET.parse(report).getroot()
        receipt['report_sha256'] = sha(out / 'junit.xml')
        receipt['junit'] = {k: int(xml.attrib[k]) for k in ('tests', 'failures', 'errors', 'skipped')}
        receipt['executed_tests'] = [c.attrib['name'] for c in xml.findall('testcase')]
    for path in sorted((out / 'results').glob('*.json')):
        receipt['results'][path.name] = sha(path)
    save(out / 'receipt.json', receipt)
    if run.returncode == 0:
        assert receipt['junit'] == dict(tests=2, failures=0, errors=0, skipped=0)
        assert sorted(receipt['executed_tests']) == sorted(context['expected_tests'])
        assert set(receipt['results']) == {'choose.json', 'skip.json'}
    print(json.dumps({'attempt': attempt, 'exit_code': run.returncode, 'junit': receipt.get('junit')}))
    return run.returncode


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1]))
