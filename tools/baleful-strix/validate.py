"""Verify Baleful Strix's frozen roster, strict readers and native comparisons."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from xml.etree import ElementTree

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '3c773af7'
NAME = 'Baleful Strix'
IDENTITY = '37688720-03de-4eca-a82d-a0afe8d58adc'
POOL = 'data/selected-pool/frozen/pool.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
PINS = 'data/reference-engines.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/baleful-strix/windows.json'
SCOPE = 'tools/baleful-strix'
RULE_NUMBERS = (
    '107.4a', '113.7a', '115.10a', '117.1a', '121.1', '121.4', '121.6a',
    '202.2', '202.3', '205.2b', '302.1', '400.7', '509.1b', '510.1c',
    '601.2h', '603.2', '603.3', '603.3a', '603.6a', '608.2c',
    '613.1d', '613.1f', '613.1g', '702.2a', '702.2b', '702.2c', '702.2e',
    '702.9a', '702.9b', '704.5b', '704.5h',
)
SEATS = ('One', 'Two')
ORIGINALS = {
    'forge': {'BasicBlockTests'},
    'xmage': {'DeathtouchTest', 'TorporOrbTest', 'SpotterThopterTest', 'AlibouAncientWitnessTest',
              'SianiEyeOfTheStormTest', 'TheScarabGodTest', 'GravenLoreTest', 'OathOfJaceTest',
              'BrainInAJarTest'},
}
OTHER_GAPS = {
    '0b000f6bc330f2417bf4ff334c40f6c667035788cfee24f12126fdb87ec34a36': ('Hurkyl\'s Recall', 2),
    'df979b6486e582847798138630a5c439e253c3548ff752d11fe30922d4027ab3': ('Snapcaster Mage', 1),
}


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def printed_names(row):
    return [row['name'], *(face['name'] for face in row['faces'])]


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    pool, backlog, admission = map(read, (POOL, BACKLOG, ADMISSION))
    frozen, owner = pool['matrix'][IDENTITY], backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not owner['semantic_references'] and not frozen['whole_card_support_certified']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert not oracle.get('all_parts') and not frozen['deck_limit_exception']
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {row['paragraph_id']: row['oracle_text'] for row in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    ticket = (ROOT / owner['ticket']).read_text()
    assert all(item in ticket for item in (IDENTITY, frozen['oracle_object_hash'], *exact))

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    live = build()
    indexed = {card['name'] for card in live['cards'] if card['definition_registered']}
    card, = [card for card in live['cards'] if card['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert current - indexed == {'Veil of Summer', 'Rough', 'Tumble'} and indexed <= current

    def selected(names):
        return {identity for identity in pool['selected_card_ids']
                if names.intersection(printed_names(pool['matrix'][identity]))}

    old_selected, current_selected = selected(old), selected(current)
    assert current_selected == old_selected | {IDENTITY}
    assert (len(old_selected), len(current_selected), len(pool['selected_card_ids'])) == (156, 157, 745)
    histograms = [Counter(), Counter()]
    affected = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        earlier, later = members - old_selected, members - current_selected
        histograms[0][len(earlier)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY not in members:
            continue
        other_name, copies = OTHER_GAPS[key]
        other_id, = later
        assert pool['matrix'][other_id]['name'] == other_name and earlier == later | {IDENTITY}
        assert variant['main'][IDENTITY] == copies and IDENTITY not in variant['sideboard']
        assert not admission[key]['play_accepted']
        archetype, = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
        assert archetype == 'Dimir Tempo'
        affected[key] = {
            'archetype': archetype, 'main_copies': copies, 'sideboard_copies': 0,
            'missing_before': {IDENTITY: NAME, other_id: other_name},
            'missing_after': {other_id: other_name},
            'production_play_accepted': False,
        }
    assert affected.keys() == set(frozen['source_list_usage']) == OTHER_GAPS.keys()
    assert [hist[0] for hist in histograms] == [343, 343] and len(pool['variants']) == 1595
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                    owner['ticket'], 'docs/coverage/c03/definition-complete-admission.json'}
    return {
        'base_commit': git('rev-parse', BASE), 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_definitions': {'base': len(old), 'current': len(current)},
        'selected_identities': 745, 'selected_definitions': {'base': len(old_selected), 'current': len(current_selected)},
        'frozen_variants': 1595, 'affected_variants': affected,
        'missing_definition_histograms': dict(zip(('base', 'current'), histograms)),
        'definition_complete_variants': {'base': 343, 'current': 343},
        'qualification_granted': False,
    }


def development(run, binary):
    names = catalogue(run / 'current-catalogue.txt')
    pool = read(POOL)
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []
    control = {'main': {NAME: 2, 'Island': 29, 'Swamp': 29}, 'sideboard': {}}
    result = {}

    def preflight(name, decks, error=None):
        config['setup']['decks'] = decks
        fixture = run / f'development-{name}.json'
        write(fixture, config)
        check = subprocess.run([binary.resolve(), '--check-development', fixture],
                               capture_output=True, text=True, timeout=15)
        fixture.with_suffix('.stdout').write_text(check.stdout)
        fixture.with_suffix('.stderr').write_text(check.stderr)
        if error is None:
            assert check.returncode == 0, check.stderr
            assert f'worker was reaped (fixture SHA-256 {sha(fixture)})' in check.stdout
        else:
            assert check.returncode != 0 and error in check.stderr, check
        result[name] = {'fixture_sha256': sha(fixture), 'exit_code': check.returncode, 'expected_error': error}

    preflight('control', [control, control])
    for key, (missing, _) in OTHER_GAPS.items():
        variant = pool['variants'][key]

        def stock_name(identity):
            aliases = printed_names(pool['matrix'][identity])
            return next((name for name in aliases if name in names), aliases[0])

        deck = {zone: {stock_name(card): count for card, count in variant[zone].items()}
                for zone in ('main', 'sideboard')}
        assert all(len(deck[zone]) == len(variant[zone]) for zone in deck)
        assert [sum(deck[zone].values()) for zone in ('main', 'sideboard')] == [60, 15]
        error = f'{missing}: no supported game definition'
        preflight(f'{key[:8]}-slot-one', [deck, control], error)
        preflight(f'{key[:8]}-slot-two', [control, deck], error)
    return result


def cases(windows):
    return {f'{name}-{seat}' for name in windows for seat in SEATS}


def replays(run, binary_dir):
    cli = run / 'cli'
    cli.mkdir()

    def invoke(program, *args, error=None):
        check = subprocess.run([binary_dir.resolve() / program, *map(str, args)],
                               capture_output=True, timeout=20)
        if error is None:
            assert check.returncode == 0, check.stderr.decode()
        else:
            assert check.returncode != 0 and not check.stdout and error in check.stderr, check
        return check

    def check_recording(path):
        assert b'Rules replay verified' in invoke('mtg-runner', 'rules-verify', path).stdout
        recording = read(path)
        decisions = recording['case']['decisions']
        hashes = []
        for index, checkpoint in enumerate(recording['checkpoints']):
            assert checkpoint['resolution_prompt'] is None
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                output = json.loads(raw)
                assert output['verified'] and output['inspection'] is None
                frame = output['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                assert own['state']['public_objects'] == other['state']['public_objects']
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for action, action_index in [(frame['previous_decision'], index - 1), (frame['next_decision'], index)]:
                    if 0 <= action_index < len(decisions):
                        actor, decision = decisions[action_index]['actor'], decisions[action_index]['action']
                        assert action == {'actor': actor, 'action': decision if actor == seat else None}
                    else:
                        assert action is None
                for hidden in other['state']['own_hand']:
                    assert str(hidden['id']) not in own['characteristics']
                    assert str(hidden['id']) not in own.get('mana_values', {})
                    if hidden['card'] in ('Ponder', 'Mountain', 'Brainstorm'):
                        assert hidden['card'].encode() not in raw
                assert b'"random_outcomes"' not in raw and b'"libraries"' not in raw
                hashes.append(sha256(raw).hexdigest())
        final = len(recording['checkpoints']) - 1
        inspection = invoke('mtg-desktop', path, '--frame', final, '--inspect').stdout
        assert json.loads(inspection)['inspection']['Game']['checkpoint'] == recording['checkpoints'][-1]
        return path.stem, {'recording_sha256': sha(path), 'permitted_views_sha256': hashes}

    recordings = sorted((run / 'recordings').glob('*.json'))
    wanted = cases(read(WINDOWS) + ['bot-draw', 'empty-library', 'off-turn', 'pooled-mana', 'layers'])
    assert {path.stem for path in recordings} == wanted
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, recordings))
    write(cli / 'frame-hashes.json', frames)

    rejected = {}
    for seat_index, seat in enumerate(SEATS):
        path = run / f'recordings/draw-{seat}.json'
        illegal, leaked = read(path), read(path)
        action = illegal['case']['decisions'][0]['action']['PayWithManaAbilities']['action']['CastCreature']
        action['payment'] = [0, 2, 0, 0, 0, 0]
        leaked['checkpoints'][-1]['observations'][1 - seat_index]['revealed_cards'] = ['Ponder']
        for label, mutation, error in [
            (f'illegal-payment-{seat}', illegal, b'mana'),
            (f'altered-opponent-observation-{seat}', leaked, b'rules recording mismatch'),
        ]:
            mutated = cli / f'{label}.json'
            write(mutated, mutation)
            rejected[label] = {}
            for program in ('mtg-runner', 'mtg-desktop'):
                args = ('rules-verify', mutated) if program == 'mtg-runner' else (mutated,)
                check = invoke(program, *args, error=error)
                (cli / f'{label}-{program}.log').write_bytes(check.stderr)
                rejected[label][program] = check.stderr.decode().strip()
    sample = read(recordings[0])
    views = sum(len(row['permitted_views_sha256']) for row in frames.values())
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recording_schema': sample['schema'], 'recordings': len(recordings), 'checkpoints': views // 2,
        'desktop_permitted_views': views, 'desktop_explicit_inspections': len(recordings),
        'negative_replays': rejected,
    }


def compare(rust, forge, xmage):
    def projections(folder):
        return {path.stem: read(path) for path in folder.glob('*.json')}

    rust_head, _ = (rust / 'project.revision').read_text().splitlines()
    reference = projections(rust / 'projections')
    assert reference.keys() == cases(read(WINDOWS))
    engines = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert not (run / 'project-source.status').read_bytes()
        head, tree = (run / 'project.revision').read_text().splitlines()
        assert git('rev-parse', head + '^{tree}') == tree
        assert not git('diff', '--name-only', rust_head, head, '--',
                       'Cargo.toml', 'Cargo.lock', 'crates', 'data', WINDOWS,
                       f'{SCOPE}/run-native.sh', f'{SCOPE}/{engine}')
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / SCOPE / engine / 'MagicAiBalefulStrixTest.java')
        assert (run / 'runner.sha256').read_text().split()[0] == sha(ROOT / SCOPE / 'run-native.sh')
        pin = (run / 'revision').read_text().strip()
        assert pin == read(PINS)[engine]['revision']
        tests = [row for xml in sorted((run / 'reports').glob('TEST-*.xml'))
                 for row in ElementTree.parse(xml).iter('testcase')]
        assert all(row.find(tag) is None for row in tests for tag in ('failure', 'error', 'skipped'))
        authored = [test for test in tests if test.get('classname').endswith('.MagicAiBalefulStrixTest')]
        originals = [test for test in tests if test not in authored]
        assert len(authored) == len(reference)
        assert {test.get('classname').rsplit('.', 1)[-1] for test in originals} == ORIGINALS[engine]
        native = projections(run / 'projection')
        assert native.keys() == reference.keys()
        differences = {name: row for name, row in native.items() if reference[name] != row}
        engines[engine] = {
            'revision': pin, 'project_commit': head, 'paired_cases': len(authored),
            'matches': len(native) - len(differences), 'differences': differences,
            'originals_passed': sorted(f'{test.get("classname")}#{test.get("name")}' for test in originals),
            'projections_sha256': {path.stem: sha(path) for path in (run / 'projection').glob('*.json')},
        }
    return {'rust_commit': rust_head, 'window_inputs_sha256': sha(ROOT / WINDOWS),
            'rust_projections': reference, 'engines': engines}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('roster', 'development', 'replays', 'compare'))
    parser.add_argument('paths', type=Path, nargs='+')
    args = parser.parse_args()
    *inputs, output = args.paths
    result = globals()[args.mode](*inputs)
    write(output, result)
    if args.mode == 'compare' and any(engine['differences'] for engine in result['engines'].values()):
        sys.exit('Pinned engine and Rust projections differ. See the written comparison.')
