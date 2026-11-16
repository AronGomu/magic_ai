#!/usr/bin/env python3
"""Run narrow combat adapters with immutable input/source execution receipts."""
import argparse
import json
import os
import shutil
import subprocess
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha, validate_variant
from normalize_oracle import atomic_json


def run(engine, family="combat", variant=None):
    validate_variant(family, variant)
    if variant and engine != "xmage":
        raise ValueError("Only XMage has the zone-projection variant; Forge evidence is unchanged")
    if family not in ("combat", "counter", "fetch", "lands", "removal", "daze", "force", "surveil", "channeler", "heat", "bauble", "lessons", "cutter", "talent", "cantrips", "negation", "modals", "control", "price", "divided", "replicate", "karakas", "flash", "entry", "beanstalk", "mana", "thoughtseize", "flute", "revolt", "surgical"): raise ValueError("Unknown family")
    repo = ROOT / '.tmp/references' / engine
    pin = json.loads((ROOT / 'data/reference-engines.json').read_text())[engine]['revision']
    if subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() != pin:
        raise ValueError('Wrong reference revision')
    if subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo, text=True).strip():
        raise ValueError('Modified tracked reference sources')
    module, package = ('Mage.Tests', 'org.mage.test.magicai') if engine == 'xmage' else ('forge-gui-desktop', 'forge.ai.simulation')
    name = {'combat': 'MagicAiCombatAdapterTest', 'counter': 'MagicAiCounterAdapterTest', 'fetch': 'MagicAiFetchAdapterTest', 'lands': 'MagicAiLandAdapterTest', 'removal': 'MagicAiRemovalAdapterTest', 'daze': 'MagicAiDazeAdapterTest', 'force': 'MagicAiForceAdapterTest', 'surveil': 'MagicAiSurveilAdapterTest', 'channeler': 'MagicAiChannelerAdapterTest', 'heat': 'MagicAiHeatAdapterTest', 'bauble': 'MagicAiBaubleAdapterTest', 'lessons': 'MagicAiLessonAdapterTest', 'cutter': 'MagicAiCutterAdapterTest', 'talent': 'MagicAiTalentAdapterTest', 'cantrips': 'MagicAiCantripAdapterTest', 'negation': 'MagicAiNegationAdapterTest', 'modals': 'MagicAiModalAdapterTest', 'control': 'MagicAiControlAdapterTest', 'price': 'MagicAiPriceAdapterTest', 'divided': 'MagicAiDividedAdapterTest', 'replicate': 'MagicAiReplicateAdapterTest', 'karakas': 'MagicAiKarakasAdapterTest', 'flash': 'MagicAiFlashAdapterTest', 'entry': 'MagicAiEntryAdapterTest', 'beanstalk': 'MagicAiBeanstalkAdapterTest', 'mana': 'MagicAiManaAdapterTest', 'thoughtseize': 'MagicAiThoughtseizeAdapterTest', 'flute': 'MagicAiFluteAdapterTest', 'revolt': 'MagicAiRevoltAdapterTest', 'surgical': 'MagicAiSurgicalAdapterTest'}[family]
    if variant:
        name = 'MagicAiReplicateZonesAdapterTest'
    adapter = ROOT / 'tools/adapters' / engine / (name + '.java')
    target = repo / module / 'src/test/java' / package.replace('.', '/') / adapter.name
    output = ROOT / 'artifacts/differential' / family / engine
    if variant:
        output = ROOT / 'artifacts/differential' / family / variant / engine
    output.mkdir(parents=True, exist_ok=True)
    receipt_path = output / 'receipt.json'
    if target.exists() and target.read_bytes() != adapter.read_bytes():
        if not receipt_path.exists() or sha(target) != json.loads(receipt_path.read_text())['adapter_sha256']:
            raise ValueError('Conflicting adapter in checkout')
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(adapter, target)
    inputs = {p.name: sha(p) for p in sorted((ROOT / 'fixtures' / family).glob('*.json'))}
    command = [str(ROOT / '.tmp/toolchains/apache-maven-3.9.11/bin/mvn'), '-B', '-ntp',
        '-f', str(repo / 'pom.xml'), '-Dmaven.repo.local=' + str(ROOT / '.tmp/m2'),
        '-pl', module, '-am', '-Dtest=' + name, '-Dsurefire.failIfNoSpecifiedTests=false',
        '-Djava.awt.headless=true', '-Dmagicai.scenarios=' + str(ROOT / 'fixtures' / family),
        '-Dmagicai.output=' + str(output), 'test']
    log = ROOT / 'artifacts/reference-tests' / (engine + '-' + family + ('-' + variant if variant else '') + '-adapter.log')
    with log.open('w') as stream:
        result = subprocess.run(command, cwd=repo, env={**os.environ, 'MAVEN_OPTS': '-Xmx4g'}, stdout=stream, stderr=subprocess.STDOUT)
    receipt = dict(revision=pin, adapter_sha256=sha(adapter), inputs=inputs, command=command,
        exit_code=result.returncode, log_sha256=sha(log), results={})
    # Save failed receipts too; fixes can replace only this exact project-owned adapter.
    atomic_json(receipt_path, receipt)
    if result.returncode == 0:
        report = repo / module / 'target/surefire-reports' / ('TEST-' + package + '.' + name + '.xml')
        suite = ET.parse(report).getroot()
        receipt['junit'] = {k: int(suite.attrib[k]) for k in ('tests', 'failures', 'errors', 'skipped')}
        if receipt['junit'] != dict(tests=len(inputs), failures=0, errors=0, skipped=0):
            raise ValueError('Incomplete reference execution')
        if inputs != {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}:
            raise ValueError('Inputs changed during execution')
        receipt['results'] = {name: sha(output / name) for name in inputs}
        archived = ROOT / 'artifacts/reference-tests' / report.name
        shutil.copyfile(report, archived)
        receipt['report_sha256'] = sha(archived)
        atomic_json(receipt_path, receipt)
    print(json.dumps({'engine': engine, 'exit_code': result.returncode, 'junit': receipt.get('junit')}))
    return result.returncode

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('engine', choices=['xmage', 'forge'])
    parser.add_argument('--family', choices=['combat','counter','fetch','lands','removal','daze','force','surveil','channeler','heat','bauble','lessons','cutter','talent','cantrips','negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute', 'revolt', 'surgical'], default='combat')
    parser.add_argument('--variant', choices=['authoritative-zones'])
    args=parser.parse_args()
    raise SystemExit(run(args.engine,args.family,args.variant))
