#!/usr/bin/env python3
"""Reconcile archived baseline executions with source-linked case dispositions.
Applicability and whole-card validation are never inferred from a passing test.
"""
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path

from compare_damage_scenarios import ROOT, ENGINES, reference_results, sha
from normalize_oracle import atomic_json

SOURCES = {
    'org.mage.test.serverside.AbilityPickerTest':
        'Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java',
    'org.mage.test.cards.rules.LegendRuleTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/rules/LegendRuleTest.java',
    'org.mage.test.cards.abilities.keywords.ReplicateTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java',
    'org.mage.test.cards.copy.IsochronScepterTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java',
    'org.mage.test.cards.triggers.damage.DamageMultiTriggerTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiTriggerTest.java',
    'org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java',
    'org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java',
    'org.mage.test.cards.replacement.TorporOrbTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java',
    'org.mage.test.cards.control.ExchangeControlTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java',
    'org.mage.test.cards.abilities.keywords.DeliriumTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java',
    'org.mage.test.cards.abilities.oneshot.library.SurveilTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java',
    'org.mage.test.cards.triggers.events.SearchShuffleTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/triggers/events/SearchShuffleTest.java',
    'org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java',
    'org.mage.test.mulligan.LondonMulliganTest':
        'Mage.Tests/src/test/java/org/mage/test/mulligan/LondonMulliganTest.java',
    'forge.ai.simulation.OpeningHandTest':
        'forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java',
    'org.mage.test.combat.FirstStrikeTest':
        'Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java',
    'org.mage.test.combat.LifelinkInCombatTest':
        'Mage.Tests/src/test/java/org/mage/test/combat/LifelinkInCombatTest.java',
    'org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest':
        'Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java',
    'forge.game.mana.ManaCostBeingPaidTest':
        'forge-game/src/test/java/forge/game/mana/ManaCostBeingPaidTest.java',
    'forge.ai.simulation.GameSimulationTest':
        'forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java',
}


def main():
    pins_path = ROOT / 'data/reference-engines.json'
    pins = json.loads(pins_path.read_text())
    comparison_path = ROOT / 'artifacts/differential/damage-comparison.json'
    comparison = json.loads(comparison_path.read_text())
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/rules').glob('*.json')}
    for engine in ENGINES:
        _, receipt_hash = reference_results(ROOT, engine, inputs)
        if comparison['reference_receipts'][engine] != receipt_hash:
            raise ValueError('Comparison is stale: ' + engine)
    comparisons = {c['scenario']: (c, comparison_path, inputs) for c in comparison['cases']}
    combat_path = ROOT / 'artifacts/differential/combat-comparison.json'
    if combat_path.exists():
        combat = json.loads(combat_path.read_text())
        combat_inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/combat').glob('*.json')}
        for engine in ENGINES:
            _, receipt_hash = reference_results(ROOT, engine, combat_inputs, 'combat')
            if combat['reference_receipts'][engine] != receipt_hash:
                raise ValueError('Combat comparison is stale: ' + engine)
        comparisons.update({c['scenario']: (c, combat_path, combat_inputs) for c in combat['cases']})
    for engine in ENGINES:
        relative = 'artifacts/reference-tests/' + (
            'xmage-lightning-bolt-result.json' if engine == 'xmage' else 'forge-baseline-result.json')
        baseline = json.loads((ROOT / relative).read_text())
        if baseline['revision'] != pins[engine]['revision']:
            raise ValueError('Baseline revision mismatch')
        suites = [baseline] if engine == 'xmage' else baseline['suites']
        if engine == 'xmage':
            combat_baseline_path = 'artifacts/reference-tests/xmage-combat-baseline-result.json'
            combat_baseline = json.loads((ROOT / combat_baseline_path).read_text())
            if combat_baseline['revision'] != baseline['revision']:
                raise ValueError('Combat baseline revision mismatch')
            if sha(ROOT / combat_baseline['log']) != combat_baseline['log_sha256']:
                raise ValueError('Combat baseline log hash mismatch')
            suites += combat_baseline['suites']
            pins[engine]['combat_baseline_evidence'] = combat_baseline_path
            counter_path = 'artifacts/reference-tests/xmage-counterspell-baseline-result.json'
            counter = json.loads((ROOT / counter_path).read_text())
            if counter['revision'] != baseline['revision'] or sha(ROOT / counter['log']) != counter['log_sha256']:
                raise ValueError('Invalid Counterspell baseline evidence')
            suites += counter['suites']
            pins[engine]['counterspell_baseline_evidence'] = counter_path

            control_path = 'artifacts/reference-tests/xmage-control-baseline-result.json'
            control = json.loads((ROOT / control_path).read_text())
            if control['revision'] != baseline['revision'] or sha(ROOT / control['log']) != control['log_sha256']:
                raise ValueError('Invalid control baseline evidence')
            for suite in control['suites']:
                if sha(ROOT / suite['source']) != suite['source_sha256']:
                    raise ValueError('Modified control baseline source')
            suites += control['suites']
            pins[engine]['control_baseline_evidence'] = control_path
            price_path = 'artifacts/reference-tests/xmage-price-baseline-result.json'
            price = json.loads((ROOT / price_path).read_text())
            if price['revision'] != baseline['revision'] or sha(ROOT / price['log']) != price['log_sha256']:
                raise ValueError('Invalid Price baseline evidence')
            for suite in price['suites']:
                if sha(ROOT / suite['source']) != suite['source_sha256']:
                    raise ValueError('Modified Price baseline source')
            suites += price['suites']
            pins[engine]['price_baseline_evidence'] = price_path
            divided_path = 'artifacts/reference-tests/xmage-divided-baseline-result.json'
            divided = json.loads((ROOT / divided_path).read_text())
            if divided['revision'] != baseline['revision'] or sha(ROOT / divided['log']) != divided['log_sha256']:
                raise ValueError('Invalid divided-damage baseline evidence')
            for suite in divided['suites']:
                if sha(ROOT / suite['source']) != suite['source_sha256']:
                    raise ValueError('Modified divided-damage baseline source')
            suites += divided['suites']
            pins[engine]['divided_baseline_evidence'] = divided_path
            replicate_path = 'artifacts/reference-tests/xmage-replicate-baseline-result.json'
            replicate = json.loads((ROOT / replicate_path).read_text())
            if (replicate['revision'] != baseline['revision'] or replicate['exit_code'] != 0
                    or sha(ROOT / replicate['log']) != replicate['log_sha256']):
                raise ValueError('Invalid replicate baseline evidence')
            for suite in replicate['suites']:
                if sha(ROOT / suite['source']) != suite['source_sha256']:
                    raise ValueError('Modified replicate baseline source')
            suites += replicate['suites']
            pins[engine]['replicate_baseline_evidence'] = replicate_path
            karakas_path = 'artifacts/reference-tests/xmage-karakas-baseline-result.json'
            karakas = json.loads((ROOT / karakas_path).read_text())
            if (karakas['revision'] != baseline['revision'] or karakas['exit_code'] != 0
                    or sha(ROOT / karakas['log']) != karakas['log_sha256']):
                raise ValueError('Invalid Karakas baseline evidence')
            for suite in karakas['suites']:
                if sha(ROOT / suite['source']) != suite['source_sha256']:
                    raise ValueError('Modified Karakas baseline source')
            suites += karakas['suites']
            pins[engine]['karakas_baseline_evidence'] = karakas_path





            for family in ('search-shuffle', 'surveil', 'delirium'):
                path = f'artifacts/reference-tests/xmage-{family}-baseline-result.json'
                evidence = json.loads((ROOT / path).read_text())
                if (evidence['revision'] != baseline['revision']
                        or sha(ROOT / evidence['log']) != evidence['log_sha256']
                        or sha(ROOT / evidence['source']) != evidence['source_sha256']):
                    raise ValueError(f'Invalid {family} baseline evidence')
                suites.append({'suite': evidence['suite'], **evidence['junit'],
                    'report': evidence['report'], 'report_sha256': evidence['report_sha256']})
                pins[engine][family.replace('-', '_') + '_baseline_evidence'] = path

        opening_path = f'artifacts/reference-tests/{engine}-opening-baseline-result.json'
        opening_baseline = json.loads((ROOT / opening_path).read_text())
        if opening_baseline['revision'] != baseline['revision']:
            raise ValueError('Opening baseline revision mismatch')
        if sha(ROOT / opening_baseline['log']) != opening_baseline['log_sha256']:
            raise ValueError('Opening baseline log hash mismatch')
        suites += opening_baseline['suites']
        pins[engine]['opening_baseline_evidence'] = opening_path
        inventory_path = ROOT / 'data/references' / engine / 'test-inventory.json'
        inventory = json.loads(inventory_path.read_text())
        if inventory['revision'] != baseline['revision']:
            raise ValueError('Source inventory revision mismatch')
        sources = {r['path']: r for r in inventory['files']}
        dispositions = []
        for suite in suites:
            report = ROOT / suite['report']
            digest = suite.get('report_sha256', suite.get('sha256'))
            if sha(report) != digest:
                raise ValueError('Baseline XML hash mismatch')
            document = ET.fromstring(report.read_bytes())
            for field in ('tests', 'errors', 'failures', 'skipped'):
                if int(document.attrib[field]) != suite[field]:
                    raise ValueError('Baseline count mismatch')
            if len(document.findall('testcase')) != suite['tests']:
                raise ValueError('Missing baseline test cases')
            path = SOURCES[suite['suite']]
            source = ROOT / '.tmp/references' / engine / path
            if sha(source) != sources[path]['sha256']:
                raise ValueError('Modified upstream source')
            source_lines = source.read_text().splitlines()
            for case in document.findall('testcase'):
                if case.attrib['classname'] != suite['suite']:
                    raise ValueError('Unexpected test class')
                name = case.attrib['name']
                method = name.split('[', 1)[0]
                lines = [i for i, line in enumerate(source_lines, 1)
                         if re.search(r'\bvoid\s+' + re.escape(method) + r'\s*\(', line)]
                if len(lines) != 1:
                    raise ValueError('Ambiguous source method: ' + method)
                status = next((tag for tag in ('error', 'failure', 'skipped') if case.find(tag) is not None), 'passed')
                entry = {
                    'case': name, 'method': method, 'file': path, 'line': lines[0],
                    'source': sources[path]['source'], 'source_sha256': sources[path]['sha256'],
                    'upstream_execution': status, 'applicability': 'unreviewed',
                    'rust_implementation': 'pending', 'differential': 'pending',
                    'evidence': suite['report'], 'evidence_sha256': digest,
                }
                if suite['suite'].endswith('SatyrFiredancerTest'):
                    entry['applicability'] = 'damage-trigger interaction pending; original test preserved'
                    if method == 'testPriceOfProgressMultiplayer':
                        entry['applicability'] = 'multiplayer outside two-player release scope; two-player damage-trigger interaction pending'
                        entry['related_development_scenarios'] = [str(p.relative_to(ROOT)) for p in sorted((ROOT / 'fixtures/price').glob('*.json'))]
                if suite['suite'].endswith(('DamageMultiTriggerTest', 'DamageMultiLifelinkTriggerTest')):
                    entry['applicability'] = 'shared multi-damage, source-dependent lifelink and life-gain/damage-trigger interactions'
                    entry['rust_implementation'] = 'pending: damage events, source properties, lifelink and triggered life-gain interactions'
                    entry['differential'] = 'not run: upstream @Ignore retained' if status == 'skipped' else 'original baseline only; Rust interaction translation pending'
                if suite['suite'].endswith(('ReplicateTest', 'IsochronScepterTest')):
                    entry['applicability'] = 'replicate, card-copy casting, granted abilities and independent additional costs'
                    entry['rust_implementation'] = 'pending: original scenario translation; targeted printed replicate has separate Rust fixtures'
                    entry['differential'] = 'not run: upstream @Ignore retained' if status == 'skipped' else 'original baseline only; shared Rust/reference scenarios pending'
                if suite['suite'].endswith(('AbilityPickerTest', 'LegendRuleTest')):
                    entry['applicability'] = 'legend rule or ability selection; Sharkey activation restrictions and fused/split UI cases require separate applicability review'
                    entry['rust_implementation'] = 'pending: independent reference comparison; Karakas and printed legend choices have separate Rust fixtures'
                    entry['differential'] = 'original baseline passed; ten separate shared Karakas/legend fixtures agree; exact original scenario equivalence pending'
                if method == 'testGildedDrakeCopyExchange':
                    entry.update(applicability='Relevant copy/control persistence interaction; upstream @Ignore',
                        rust_implementation='pending: spell/permanent copies and control layers',
                        differential='not run: upstream-disabled case; whole-card qualification remains blocked',
                        upstream_issue='https://github.com/magefree/mage/issues/8742')
                if engine == 'xmage' and method in comparisons:
                    comparison_case, evidence_path, evidence_inputs = comparisons[method]
                    if comparison_case['scenario_sha256'] != evidence_inputs[method + '.json']:
                        raise ValueError('Stale comparison input')
                    entry.update({
                        'applicability': 'shared rules fixture; full card coverage remains unreviewed',
                        'rust_implementation': 'scenario passes; full card implementation pending',
                        'differential': 'three-engine final projection agrees; intermediate decisions pending'
                            if comparison_case['equal'] else 'unresolved mismatch',
                        'differential_evidence': str(evidence_path.relative_to(ROOT)),
                        'differential_sha256': sha(evidence_path),
                    })
                dispositions.append(entry)
            sources[path]['disposition'] = 'see per-case dispositions.json; baseline execution recorded'
        atomic_json(ROOT / 'data/references' / engine / 'dispositions.json', {
            'revision': baseline['revision'], 'scope': 'Executed baseline cases only; full applicability review remains pending',
            'cases': dispositions,
        })
        atomic_json(inventory_path, inventory)
        pins[engine].pop('tests_run', None)
        pins[engine]['baseline_evidence'] = relative
        pins[engine]['full_applicability_review_complete'] = False
        print(json.dumps({'engine': engine, 'recorded_baseline_executions': len(dispositions)}))
    atomic_json(pins_path, pins)


if __name__ == '__main__':
    main()
