"""Archive pinned opening/mulligan sources and execute seven original XMage tests.

The Forge tracked-text search is bounded to desktop tests. Its OpeningHandTest
tests AI strategy; it is not claimed as a Leyline pregame rules test.
"""
import json
import os
import shutil
import subprocess
import time
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha

METHODS = ['testLondonMulligan_' + suffix for suffix in (
    'NoMulligan', 'OneMulligan', 'TwoMulligan', 'FreeMulligan_NoMulligan',
    'FreeMulligan_OneMulligan', 'FreeMulligan_TwoMulligan', 'AlwaysMulligan')]
CLASS = 'org.mage.test.mulligan.LondonMulliganTest'
SOURCES = {
    'xmage': [
        'LICENSE.txt',
        'Mage.Tests/src/test/java/org/mage/test/mulligan/LondonMulliganTest.java',
        'Mage.Tests/src/test/java/org/mage/test/mulligan/MulliganTestBase.java',
        'Mage/src/main/java/mage/game/GameImpl.java',
        'Mage/src/main/java/mage/game/mulligan/LondonMulligan.java',
        'Mage/src/main/java/mage/abilities/keyword/LeylineAbility.java',
        'Mage/src/main/java/mage/players/StubPlayer.java',
    ],
    'forge': [
        'LICENSE',
        'forge-game/src/main/java/forge/game/GameAction.java',
        'forge-game/src/main/java/forge/game/mulligan/MulliganService.java',
        'forge-game/src/main/java/forge/game/mulligan/LondonMulligan.java',
        'forge-game/src/main/java/forge/game/mulligan/AbstractMulligan.java',
        'forge-game/src/main/java/forge/game/phase/PhaseHandler.java',
        'forge-ai/src/main/java/forge/ai/PlayerControllerAi.java',
        'forge-gui/res/cardsfolder/l/leyline_of_the_void.txt',
        'forge-gui-desktop/src/test/java/forge/ai/AITest.java',
        'forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java',
    ],
}


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def run():
    out = ROOT / 'artifacts/leyline-opening-reference-original'
    out.mkdir(exist_ok=False)
    pins = json.loads((ROOT / 'data/reference-engines.json').read_text())
    sources = {}
    def clean():
        for engine in SOURCES:
            repo = ROOT / '.tmp/references' / engine
            assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pins[engine]['revision']
            assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
    clean()
    for engine, paths in SOURCES.items():
        for rel in paths:
            path = ROOT / '.tmp/references' / engine / rel
            dest = out / engine / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, dest)
            sources[str(dest.relative_to(ROOT))] = sha(path)
            assert sha(dest) == sha(path)
    rule = ROOT / 'data/rules/MagicCompRules-20261106.txt'
    shutil.copy2(rule, out / rule.name)
    sources[str((out / rule.name).relative_to(ROOT))] = sha(rule)
    search = ['git', 'grep', '-n', '-E', 'Leyline|OpeningHand|opening.hand|LondonMulligan', '--', 'forge-gui-desktop/src/test/java']
    found = subprocess.run(search, cwd=ROOT / '.tmp/references/forge', capture_output=True, check=True)
    (out / 'forge-test-search.txt').write_bytes(found.stdout)
    module = 'Mage.Tests'
    command = [str(ROOT / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B', '-ntp',
               '-Dmaven.repo.local=' + str(ROOT / '.tmp/m2'), '-pl', module, '-am',
               '-Dtest=LondonMulliganTest', '-Dsurefire.failIfNoSpecifiedTests=false', '-Djava.awt.headless=true', 'test']
    context = {'scope': __doc__.strip(), 'revisions': {e: pins[e]['revision'] for e in SOURCES},
               'sources': sources, 'expected_methods': METHODS, 'class': CLASS, 'command': command,
               'forge_search': {'command': search, 'path': str((out / 'forge-test-search.txt').relative_to(ROOT)), 'sha256': sha(out / 'forge-test-search.txt')}}
    save(out / 'run-context.json', context)
    started = time.time()
    with (out / 'maven.log').open('x') as f:
        result = subprocess.run(command, cwd=ROOT / '.tmp/references/xmage', env={**os.environ, 'MAVEN_OPTS': '-Xmx4g'}, stdout=f, stderr=subprocess.STDOUT)
    clean()
    report = ROOT / '.tmp/references/xmage' / module / 'target/surefire-reports' / ('TEST-' + CLASS + '.xml')
    assert report.stat().st_mtime >= started - 2
    shutil.copy2(report, out / 'junit.xml')
    suite = ET.parse(report).getroot()
    receipt = {**context, 'exit_code': result.returncode, 'tracked_sources_unchanged': True,
               'log_sha256': sha(out / 'maven.log'), 'report_sha256': sha(out / 'junit.xml'),
               'junit': {k: int(suite.attrib[k]) for k in ('tests', 'failures', 'errors', 'skipped')},
               'executed_methods': [c.attrib['name'] for c in suite.findall('testcase')]}
    save(out / 'receipt.json', receipt)
    verify()
    print('Verified seven original XMage London mulligan tests; pinned opening sources archived')


def verify(root=ROOT):
    out = root / 'artifacts/leyline-opening-reference-original'
    receipt = json.loads((out / 'receipt.json').read_text())
    pins = json.loads((root / 'data/reference-engines.json').read_text())
    assert receipt['revisions'] == {e: pins[e]['revision'] for e in SOURCES}
    assert receipt['exit_code'] == 0 and receipt['tracked_sources_unchanged']
    assert receipt['expected_methods'] == METHODS and receipt['class'] == CLASS
    assert receipt['log_sha256'] == sha(out / 'maven.log') and receipt['report_sha256'] == sha(out / 'junit.xml')
    expected_sources = {str((out / e / rel).relative_to(root)) for e, paths in SOURCES.items() for rel in paths}
    expected_sources.add(str((out / 'MagicCompRules-20261106.txt').relative_to(root)))
    assert set(receipt['sources']) == expected_sources
    assert all(sha(root / p) == h for p, h in receipt['sources'].items())
    assert sha(root / receipt['forge_search']['path']) == receipt['forge_search']['sha256']
    assert receipt['junit'] == dict(tests=7, failures=0, errors=0, skipped=0)
    suite = ET.parse(out / 'junit.xml').getroot()
    assert {k: int(suite.attrib[k]) for k in receipt['junit']} == receipt['junit']
    cases = suite.findall('testcase')
    names = [c.attrib['name'] for c in cases]
    assert len(names) == len(set(names)) == 7 and set(names) == set(METHODS)
    assert names == receipt['executed_methods']
    assert all(not any(c.find(t) is not None for t in ('failure', 'error', 'skipped')) for c in cases)
    return {'xmage': 7, 'forge': 0}


if __name__ == '__main__':
    run()
