"""Archive the next death/token acceptance inputs without promoting card support."""
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from verify_death_boundary_references import verify
from verify_graveyard_replacement_references import verify as verify_prior


def main():
    assert verify() == {'xmage': 5, 'forge': 0}
    assert verify_prior() == {'xmage': 21, 'forge': 2}
    out = ROOT / 'artifacts/death-boundary-design'
    out.mkdir(exist_ok=False)
    pins = json.loads((ROOT / 'data/reference-engines.json').read_text())
    sources = {}
    searches = {}
    native_sources = {
        'xmage': [
            'LICENSE.txt',
            'Mage.Sets/src/mage/cards/p/PashalikMons.java',
            'Mage.Sets/src/mage/cards/h/HaywireMite.java',
            'Mage.Sets/src/mage/cards/z/ZulaportCutthroat.java',
            'Mage.Sets/src/mage/cards/f/FracturingGust.java',
            'Mage/src/main/java/mage/abilities/common/DiesThisOrAnotherTriggeredAbility.java',
            'Mage/src/main/java/mage/game/events/ZoneChangeEvent.java',
        ],
        'forge': [
            'LICENSE',
            'forge-gui/res/cardsfolder/p/pashalik_mons.txt',
            'forge-gui/res/cardsfolder/h/haywire_mite.txt',
            'forge-gui/res/cardsfolder/z/zulaport_cutthroat.txt',
            'forge-gui/res/cardsfolder/f/fracturing_gust.txt',
        ],
    }
    for engine, paths in native_sources.items():
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pins[engine]['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        for relative in paths:
            source = repo / relative
            target = out / engine / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
            assert sha(source) == sha(target)
            sources[str(target.relative_to(ROOT))] = sha(target)
        command = ['git', 'grep', '-n', '-E', 'Pashalik Mons|Haywire Mite|Zulaport Cutthroat|Fracturing Gust', '--',
                   'Mage.Tests/src/test' if engine == 'xmage' else '*src/test*']
        result = subprocess.run(command, cwd=repo, capture_output=True)
        assert result.returncode in (0, 1) and not result.stderr
        path = out / (engine + '-test-search.txt')
        path.write_bytes(result.stdout)
        searches[engine] = {'command': command, 'exit_code': result.returncode,
                            'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}

    rules = out / 'MagicCompRules-20261106.txt'
    shutil.copy2(ROOT / 'data/rules' / rules.name, rules)
    sources[str(rules.relative_to(ROOT))] = sha(rules)
    matrix_path = ROOT / 'data/card-matrix.json'
    matrix = json.loads(matrix_path.read_text())
    candidates = {c['oracle_evidence']['name']: c for c in matrix['cards']
                  if c['oracle_evidence']['name'] in ('Pashalik Mons', 'Haywire Mite', 'Zulaport Cutthroat', 'Fracturing Gust')}
    assert set(candidates) == {'Pashalik Mons', 'Haywire Mite'}
    prior = ROOT / 'artifacts/graveyard-replacement-reference-original/xmage/receipt.json'
    receipt = json.loads(prior.read_text())
    reused = next(r for r in receipt['reports'] if r['class'] == 'org.mage.test.cards.single.shm.FracturingGustTest')
    assert reused['cases'] == [{'method': 'testWithRestInPeace', 'status': 'passed'}]
    dispositions = {
        'ZulaportCutthroatTest.testDiesAndControllerDamage': {
            'assertions': 'Bolt and Cutthroat in graveyards; life [21,19].',
            'remaining': 'No Zulaport definition or opponent-life-loss instruction; existing GainLife and self-death detection are prerequisites only.',
        },
        'ZulaportCutthroatTest.testTriggersWhenDevoured': {
            'assertions': 'Devour sacrifices Cutthroat and Bears together; two triggers; final life [22,18].',
            'remaining': 'Devour/entry replacement with simultaneous selected sacrifices, Gluttonous Slime, and opponent life loss.',
        },
        'FracturingGustTest.testWithStaticAbility': {
            'assertions': 'Gust and Witch Hunt in graveyards; life [22,20] after the gain prohibition leaves.',
            'remaining': 'Hybrid mana, artifact/enchantment destruction and gain prohibition lifetime during resolution.',
        },
        'FracturingGustTest.testWithTriggerdAbility': {
            'assertions': 'Gust and Guardian Automaton in graveyards; life [25,20], combining destruction-count gain and later death trigger.',
            'remaining': 'Hybrid mana, artifact-creature types and batch destruction result accounting; retain upstream method spelling.',
        },
        'FracturingGustTest.testWithIndestructible': {
            'assertions': 'Darksteel Gargoyle survives and produces no destruction-count life gain; life [20,20].',
            'remaining': 'Artifact-creature types and actual successful destruction counting, excluding indestructible permanents.',
        },
        'FracturingGustTest.testWithRestInPeace': {
            'execution': 'Reused verified prior report; not rerun.',
            'assertions': 'Gust in graveyard, Ornithopter exiled, life [24,20]. Original method does not explicitly assert the final Rest in Peace zone.',
            'remaining': 'Actual batch destruction of artifact/enchantment permanents, including replacement source; shared case must also assert Rest in Peace exile and absence of death triggers.',
        },
    }
    for row in dispositions.values():
        row['rust_translation_complete'] = False
    report = {
        'scope': __doc__.strip(), 'pins': {e: pins[e]['revision'] for e in native_sources},
        'sources': sources, 'searches': searches,
        'search_limits': 'Tracked test text only, not an exhaustive semantic inventory. Forge hits include AI targeting and deck lists; none is claimed as a focused Pashalik or Haywire rules assertion.',
        'candidate_matrix': {'path': str(matrix_path.relative_to(ROOT)), 'sha256': sha(matrix_path)},
        'candidate_records': candidates,
        'new_original_tests': {'path': 'artifacts/death-boundary-reference-original/summary.json',
                               'sha256': sha(ROOT / 'artifacts/death-boundary-reference-original/summary.json'), 'passed': 5},
        'reused_original_test': {'receipt': str(prior.relative_to(ROOT)), 'receipt_sha256': sha(prior), 'report': reused},
        'method_dispositions': dispositions,
        'rules': ['111.8', '602.2', '603.3a', '603.6c', '603.10a', '614.6', '616.1', '700.4', '701.8', '701.21a'],
        'next_candidate': {
            'name': 'Pashalik Mons',
            'reason': 'Candidate-pool consumer of targeted death watchers and actual creature tokens, with self-sacrifice and ordinary Goblin sacrifice exercising departing sources.',
            'requirements': [
                'Keep self-death matching separate from another-Goblin-you-control filtering; XMage bypasses its other-creature filter for the source.',
                'Add shared nonmana activation with mana and selected controlled Goblin sacrifice costs. The printed sacrifice restriction is a Goblin permanent, not expressly a Goblin creature.',
                'Validate target/cost/payment before committing; preserve replacement continuation, invalid-action rollback and source identity when the source is sacrificed.',
                'Stack cost-induced death triggers above the independent activated ability; create both actual red 1/1 Goblin tokens together on resolution.',
                'Use existing named activation restrictions, APNAP order, trigger targets, token cleanup and ordinary UI/replay paths.',
                'Test own/opponent Goblins, non-Goblins, tokens, self-sacrifice, countered activation, replaced deaths, simultaneous departing watchers and transferred source controller in both native engines.',
                'Do not register a trigger-only Pashalik definition or label it whole-card support.',
            ],
            'unresolved': 'General type-changing/noncreature Goblin edge cases and continuous layers remain outside current engine support and need explicit native investigation.',
        },
        'alternative': 'Haywire Mite needs artifact-creature printed types, green-mana self-sacrifice activation, and noncreature artifact/enchantment target validation; it does not watch other tokens dying.',
        'runtime_changed': False, 'shared_native_cases_added': 0,
        'full_goal_complete': False, 'whole_card_or_deck_certified': False,
    }
    with (out / 'inspection.json').open('x') as f:
        json.dump(report, f, indent=2)
        f.write('\n')
    print('Archived five newly executed and one reused original method, native sources and next acceptance requirements')


if __name__ == '__main__':
    main()
