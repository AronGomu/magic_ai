"""Fail-closed bounded M03 comparisons; no whole-card/deck qualification.
Native original Belenon runs are retained, but are not Rust comparison credit.
"""
import argparse
import copy
import json
import hashlib
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import check_snapshot, save
from verify_m01_native import pristine_archive


def require(value, message):
    if not value:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def domains_expected():
    candidates = {'Lightning Bolt': ['Grizzly Bears', 'Invasion of Belenon', 'Jace Beleren', 'Player:One', 'Player:Two'], 'Unholy Heat': ['Grizzly Bears', 'Jace Beleren']}
    return [dict(label=label, loyalty=loyalty, defense=defense, protector='Two', stack_size=stack, candidates=copy.deepcopy(candidates))
            for label, loyalty, defense, stack in [('initial', 3, 5, 0), ('heat_stack', 3, 5, 1), ('heat_resolved', 1, 5, 0), ('bolt_stack', 1, 5, 1), ('bolt_resolved', 1, 2, 0)]]


def original_expected():
    result = {}
    for name, zone, defense, stack, grave in [
        ('entered', 'Battlefield', 4, 0, []),
        ('defeated', 'Battlefield', 0, 1, ['Explosive Impact']),
        ('stifle', 'Battlefield', 0, 2, ['Explosive Impact']),
        ('final', 'Graveyard', 0, 0, ['Explosive Impact', 'Invasion of Kaladesh', 'Stifle']),
    ]:
        result[name] = dict(siege_zone=zone, defense=defense, protector='Two' if zone == 'Battlefield' else None, thopters=[dict(power=1, toughness=1, damage=0)], graveyard=grave, stack_size=stack, step='PostcombatMain')
    return result


def project_domains(raw, xmage):
    rows = raw['checkpoints']
    if xmage:
        require(raw.get('original_assertions_passed') is True and raw.get('original_method') == 'authoredDamageDomains', 'authored XMage execution incomplete')
        # Select by genuine stack events and order, not by expected counter values.
        selected = []
        cursor = 0
        for label in ['initial', 'heat_stack', 'heat_resolved', 'bolt_stack', 'bolt_resolved']:
            def matches(row):
                names = [s['name'] for s in row['stack']]
                return row['step'] == 'Precombat Main' and (names == ['Unholy Heat'] if label == 'heat_stack' else names == ['Lightning Bolt'] if label == 'bolt_stack' else not names)
            index = next((i for i in range(cursor, len(rows)) if matches(rows[i])), None)
            require(index is not None, 'missing native authored boundary: ' + label)
            selected.append((label, rows[index])); cursor = index + 1
    else:
        require(raw.get('name') == 'authoredDamageDomains', 'Forge authored identity')
        require([r.get('label') for r in rows] == [r['label'] for r in domains_expected()], 'Forge boundary sequence')
        selected = [(r['label'], r) for r in rows]
    result = []
    for label, row in selected:
        walker = [p for p in row['battlefield'] if p['name'] == 'Jace Beleren']
        battle = [p for p in row['battlefield'] if p['name'] == 'Invasion of Belenon']
        require(len(walker) == len(battle) == 1, 'real walker and Siege must remain')
        result.append(dict(label=label, loyalty=walker[0]['loyalty'], defense=battle[0]['defense'], protector=battle[0]['protector'], stack_size=len(row['stack']), candidates=row['candidates']))
    return result


def project_original(raw):
    require(raw.get('original_method') == 'testDefeatedStifle' and raw.get('original_assertions_passed') is True, 'original body/assertions incomplete')
    rows = raw['checkpoints']; cursor = 0; result = {}
    for name in ['entered', 'defeated', 'stifle', 'final']:
        def matches(r):
            if r['step'] != 'Postcombat Main':
                return False
            stack = [s['name'] for s in r['stack']]
            if name == 'entered':
                return not stack and any(p['name'] == 'Invasion of Kaladesh' for p in r['battlefield'])
            if name == 'defeated':
                return len(stack) == 1 and 'last defense counter' in stack[0]
            if name == 'stifle':
                return len(stack) == 2 and 'Stifle' in stack
            return not stack
        index = next((i for i in range(cursor, len(rows)) if matches(rows[i])), None)
        require(index is not None, 'missing original native boundary: ' + name)
        r = rows[index]; cursor = index + 1
        siege = [p for p in r['battlefield'] if p['name'] == 'Invasion of Kaladesh']
        grave = sorted(r['graveyards'][0]); require(r['graveyards'][1] == [], 'unexpected opponent graveyard')
        if not siege:
            require('Invasion of Kaladesh' in grave, 'original Siege missing from all compared zones')
        result[name] = dict(siege_zone='Battlefield' if siege else 'Graveyard', defense=siege[0]['defense'] if siege else 0, protector=siege[0]['protector'] if siege else None, thopters=[{k:p[k] for k in ['power','toughness','damage']} for p in r['battlefield'] if p['name'] == 'Thopter Token'], graveyard=grave, stack_size=len(r['stack']), step='PostcombatMain')
    return result


def compare_domains(projections):
    require(set(projections) == {'rust', 'xmage', 'forge'}, 'three engines required')
    for engine, projection in projections.items():
        require(projection == domains_expected(), engine + ' paid target/counter checkpoint mismatch')
    return dict(checkpoints=5, candidate_sets=10, engines=['rust','xmage','forge'], original_credit=False)


def compare_original(rust, native):
    require(rust == original_expected(), 'Rust pinned-original branch mismatch')
    require(native == original_expected(), 'native pinned-original branch mismatch')
    return dict(original_method='BattleDuelTest.testDefeatedStifle', checkpoints=4, original_credit='bounded exercised method only', whole_card_qualified=False)


def native(base, engine, attempt, class_name, count):
    out = base / 'runs' / engine / attempt
    r = read(out/'receipt.json')
    require(r['exit_code'] == 0 and r['sources_unchanged'] is True and all(r['acceptance_checks'].values()), engine+' execution/source failure')
    require(r['junit'] == dict(tests=count, failures=0, errors=0, skipped=0), engine+' JUnit count')
    require(r['junit_sha256'] == sha(out/'junit.xml') and r['log_sha256'] == sha(out/'maven.log'), engine+' altered log/JUnit')
    suite = ET.parse(out/'junit.xml').getroot()
    require(len(suite.findall('testcase')) == count and not any(c.find(t) is not None for c in suite.findall('testcase') for t in ['failure','error','skipped']), engine+' incomplete JUnit cases')
    require(r['pin']['revision'] == read(ROOT/'data/reference-engines.json')[engine]['revision'], engine+' source revision')
    require(r['source_manifest_sha256'] == sha(out/'sources.json'), engine+' altered source manifest')
    files = read(out/'sources.json'); require(check_snapshot(base/engine, files), engine+' source drift')
    pristine = pristine_archive(base, engine, files, r['pin'])
    adapter = ROOT/'tools/m03-adapters'/engine/(class_name+'.java')
    require(r['adapter_sha256'] == sha(adapter) == sha(out/adapter.name), engine+' adapter drift')
    for name, digest in r['inputs'].items():
        require(sha(out/'inputs'/name) == digest, engine+' input drift')
    for name, digest in r['results'].items():
        require(sha(out/'results'/name) == digest, engine+' result drift')
    classes = {str(p.relative_to(base/engine)):sha(p) for p in (base/engine).rglob('*.class') if p.name.startswith(class_name) or p.name in ['SiegeAbility.class','SiegeDefeatedTriggeredAbility.class','SiegeDefeatedEffect.class','DamageTargetEffect.class','DamageDealEffect.class','TargetAnyTarget.class','TargetCreatureOrPlaneswalker.class']}
    require(len(classes) >= 2, engine+' compiled adapter/kernel classes missing')
    return out/'results', dict(receipt=str(out/'receipt.json'), sha256=sha(out/'receipt.json'), pristine=pristine, compiled_classes=classes)


def engine_source_hash():
    source = ROOT/'crates/mtg-replay/src/rules.rs'
    body = source.read_text().split('pub fn engine_source_hash()')[1].split('pub fn execute(')[0]
    inputs = [(source.parent/p).read_text() for p in re.findall(r'include_str!\("([^"]+)"\)', body)]
    require(len(inputs) >= 50, 'incomplete engine source guard')
    return hashlib.sha256(json.dumps(inputs, ensure_ascii=False, separators=(',', ':')).encode()).hexdigest()


def verify(xmage, forge, original_path, authored_path, output, xmage_attempt='original-02', forge_attempt='authored-02'):
    output.mkdir(parents=True, exist_ok=False)
    try:
        x, xb = native(xmage, 'xmage', xmage_attempt, 'MagicAiM03BattleOriginalTest', 3)
        f, fb = native(forge, 'forge', forge_attempt, 'MagicAiM03DamageDomainsTest', 1)
        original = read(original_path); authored = read(authored_path)
        require(original['both_observations_checked'] is True and authored['both_observations_checked'] is True, 'both Rust observations required')
        require(original['probe_sha256'] == sha(ROOT/'crates/mtg-replay/tests/m03_originals.rs'), 'original Rust probe drift')
        require(authored['probe_sha256'] == sha(ROOT/'crates/mtg-core/src/game/damageable_shared_native_tests.rs'), 'authored Rust probe drift')
        sources = {str(p.relative_to(ROOT)):sha(p) for p in (ROOT/'crates/mtg-core/src').rglob('*.rs') if p.name != 'tests.rs' and not p.name.endswith('_tests.rs')}
        require(authored['compiled_core_sources'] == sources, 'authored compiled core differs')
        require(authored['input_sha256'] == sha(ROOT/'fixtures/m03-native/domains-case.json') and authored['definitions_sha256'] == sha(ROOT/'fixtures/m03-native/domains-definitions.json'), 'Rust authored inputs drift')
        require(original['input_sha256'] == sha(ROOT/'fixtures/m03-native/kaladesh-case.json') and original['definitions_sha256'] == sha(ROOT/'fixtures/m03-native/kaladesh-definitions.json'), 'original compiled input/definition drift')
        require(original['recording']['engine_source_hash'] == engine_source_hash(), 'original compiled engine source drift')
        raw_case = read(ROOT/'fixtures/m03-native/kaladesh-case.json')
        # Match Case's explicit serde defaults without dropping any supplied key
        # or modifying either recording/input. This is not an evidence migration.
        expected_case = copy.deepcopy(raw_case)
        for key, value in [('opening', None), ('random_outcomes', [])]:
            expected_case.setdefault(key, value)
        for assertion in expected_case['assertions']:
            for key in ['creatures', 'hand_sizes', 'library_sizes']:
                assertion.setdefault(key, None)
        require(original['recording']['case'] == expected_case, 'Rust original input drift')
        domain_report = compare_domains({'rust':authored['checkpoints'], 'xmage':project_domains(read(x/'authoredDamageDomains.json'), True), 'forge':project_domains(read(f/'authoredDamageDomains.json'), False)})
        original_report = compare_original(original['stages'], project_original(read(x/'testDefeatedStifle.json')))
        belenon = read(x/'testDefeated.json'); require(belenon['original_assertions_passed'] is True, 'Belenon native original failed')
        report = dict(validator_sha256=sha(Path(__file__)), status='bounded M03 comparisons exact', qualifications_granted=0, authored=domain_report, original=original_report, native_bindings={'xmage':xb,'forge':fb}, rust_outputs={str(p):sha(p) for p in [original_path,authored_path]}, pending=['Belenon successful back-face branch requires actual anthem/color-indicator companion closure', 'P03 Siege host forms/bot routing and battle combat destinations remain explicit ticket blockers'])
        save(output/'comparison.json', report)
        return report
    except Exception as error:
        save(output/'failure.json', dict(error=repr(error)))
        raise

if __name__ == '__main__':
    p=argparse.ArgumentParser();p.add_argument('xmage',type=Path);p.add_argument('forge',type=Path);p.add_argument('original',type=Path);p.add_argument('authored',type=Path);p.add_argument('output',type=Path);p.add_argument('--xmage-attempt',default='original-02');p.add_argument('--forge-attempt',default='authored-02');a=p.parse_args()
    print(json.dumps(verify(a.xmage.resolve(),a.forge.resolve(),a.original.resolve(),a.authored.resolve(),a.output.resolve(),a.xmage_attempt,a.forge_attempt),indent=2))
