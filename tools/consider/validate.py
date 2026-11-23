"""Check Consider's frozen identity, strict replays, and pinned engine results."""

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

BASE = 'ef090b3da2436e54d6936c792f92feac72f97d40'
NAME = 'Consider'
IDENTITY = '4c9bcba6-87b5-4fb3-97ee-6fe5b739337d'
POOL = 'data/selected-pool/frozen/pool.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
PINS = 'data/reference-engines.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/consider/windows.json'
RULE_NUMBERS = ('107.4a', '115.10a', '117.1a', '121.1', '121.6a', '202.3', '304.1', '304.2',
                '400.2', '400.7', '401.2', '608.2c', '608.2n', '609.3', '614.6',
                '701.17a', '701.25a', '701.25b', '701.25c', '701.25d', '704.5b')
SEATS = ('One', 'Two')
NATIVE = {
    'forge': {'FlatMonteCarloStrategyTest': 1},
    'xmage': {'SurveilTest': 7, 'DarkbladeAgentTest': 2, 'GrandAbolisherTest': 1,
              'NeeraWildMageTest': 1, 'EyeOfDuskmantleTest': 7, 'ValMaroonedSurveyorTest': 1},
}


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    pool, backlog, admission = map(read, (POOL, BACKLOG, ADMISSION))
    frozen, owner = pool['matrix'][IDENTITY], backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not frozen['deck_limit_exception']
    assert not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    ticket = (ROOT / owner['ticket']).read_text()
    assert IDENTITY in ticket and frozen['oracle_object_hash'] in ticket
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and face['keywords'] == ['Surveil']
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    assert all(paragraph in ticket for paragraph in exact)
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    live = build()
    registered = {card['name'] for card in live['cards'] if card['definition_registered']}
    card, = [card for card in live['cards'] if card['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert current - registered == {'Veil of Summer', 'Rough', 'Tumble'} and registered <= current

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(side['name'] for side in pool['matrix'][key]['faces'])])}

    old_selected, current_selected = selected(old), selected(current)
    assert current_selected == old_selected | {IDENTITY}
    assert (len(old_selected), len(current_selected), len(pool['selected_card_ids'])) == (152, 153, 745)
    histograms = [Counter(), Counter()]
    affected, complete = set(), {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_selected, members - current_selected
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY in members:
            affected.add(key)
            assert not admission[key]['play_accepted']
            if not later:
                assert prior == {IDENTITY}
                complete[key] = {
                    'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                    'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                    'missing_before': sorted(prior), 'missing_after': sorted(later),
                    'production_play_accepted': False,
                }
    assert [hist[0] for hist in histograms] == [336, 337] and len(pool['variants']) == 1595
    assert len(complete) == 1 and affected == set(frozen['source_list_usage']) and len(affected) == 149
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS, owner['ticket']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_definitions': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_selected), 'current': len(current_selected)},
        'frozen_variants': len(pool['variants']), 'affected_variants': len(affected),
        'missing_definition_histograms': dict(zip(('base', 'current'), histograms)),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'new_definition_complete_variants': complete, 'qualification_granted': False,
    }


def development(run, binary):
    pool = read(POOL)
    names = catalogue(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    def stock_name(identity):
        row = pool['matrix'][identity]
        return next(name for name in [row['name'], *(side['name'] for side in row['faces'])] if name in names)

    key, = read(run / 'identity-a01.json')['new_definition_complete_variants']
    deck = {zone: {stock_name(card): count for card, count in pool['variants'][key][zone].items()}
            for zone in ('main', 'sideboard')}
    assert all(len(deck[zone]) == len(pool['variants'][key][zone]) for zone in deck)
    assert [sum(deck[zone].values()) for zone in ('main', 'sideboard')] == [60, 15]
    config['setup']['decks'] = [deck, deck]
    path = run / 'development-fixture.json'
    write(path, config)
    result = subprocess.run([binary.resolve(), '--check-development', path], capture_output=True, text=True)
    path.with_suffix('.stdout').write_text(result.stdout)
    path.with_suffix('.stderr').write_text(result.stderr)
    assert result.returncode == 0, result.stderr
    assert f'worker was reaped (fixture SHA-256 {sha(path)})' in result.stdout
    return {'variant': key, 'fixture_sha256': sha(path), 'validated_deck_slots': 2,
            'production_play_accepted': False}


def replays(run, binary_dir):
    cli = run / 'cli'
    cli.mkdir()

    def invoke(program, *args, success=True):
        result = subprocess.run([binary_dir.resolve() / program, *map(str, args)], capture_output=True)
        if success:
            assert result.returncode == 0, result.stderr.decode()
        else:
            assert result.returncode != 0 and not result.stdout
        return result

    def check_recording(path):
        assert b'Rules replay verified' in invoke('mtg-runner', 'rules-verify', path).stdout
        recording = read(path)
        hashes, choices = [], 0
        for index, checkpoint in enumerate(recording['checkpoints']):
            resolution = checkpoint['resolution_prompt']
            surveil = resolution and resolution.get('Surveil')
            if surveil:
                choices += 1
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                game = json.loads(raw)
                assert game['verified'] and game['inspection'] is None
                frame = game['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for decision, decision_index in [(frame['previous_decision'], index - 1),
                                                  (frame['next_decision'], index)]:
                    if 0 <= decision_index < len(recording['case']['decisions']):
                        original = recording['case']['decisions'][decision_index]
                        assert decision['actor'] == original['actor']
                        assert decision['action'] == (original['action'] if original['actor'] == seat else None)
                    else:
                        assert decision is None
                if surveil and seat == surveil['actor']:
                    assert frame['prompt'] == {'Resolution': resolution}
                if surveil and seat != surveil['actor']:
                    for card in surveil['cards']:
                        assert card['card'].encode() not in raw
                        assert str(card['id']) not in own['characteristics']
                        assert str(card['id']) not in own.get('mana_values', {})
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
                assert b'"random_outcomes"' not in raw and b'"libraries"' not in raw
                hashes.append(sha256(raw).hexdigest())
        final = len(recording['checkpoints']) - 1
        raw = invoke('mtg-desktop', path, '--frame', final, '--inspect').stdout
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == recording['checkpoints'][-1]
        return path.stem, {'frames_sha256': hashes, 'private_surveil_choices': choices}

    cases = sorted((run / 'recordings').glob('*.json'))
    names = [row['name'] for row in read(WINDOWS)] + [
        'bot-keep', 'bot-graveyard', 'bot-singleton-keep', 'rust-response', 'rust-countered']
    assert {path.stem for path in cases} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)

    mutations = {}
    for seat_index, seat in enumerate(SEATS):
        fixture = run / f'recordings/keep-{seat}.json'
        illegal, view = read(fixture), read(fixture)
        idx, = [i for i, checkpoint in enumerate(illegal['checkpoints'])
                if checkpoint['resolution_prompt'] and 'Surveil' in checkpoint['resolution_prompt']]
        prompt = illegal['checkpoints'][idx]['resolution_prompt']['Surveil']
        # The next card in the caster's library is valid but outside the private look window.
        illegal['case']['decisions'][idx]['action']['Resolve']['choice']['Surveil']['top'] = [prompt['cards'][0]['id'] + 1]
        view['checkpoints'][idx]['observations'][1 - seat_index]['revealed_cards'] = [prompt['cards'][0]['card']]
        mutations.update({f'outside-look-{seat}': illegal, f'altered-opponent-observation-{seat}': view})
    for name, mutation in mutations.items():
        path = cli / f'{name}.json'
        write(path, mutation)
        for program in ('mtg-runner', 'mtg-desktop'):
            args = ('rules-verify', path) if program == 'mtg-runner' else (path,)
            result = invoke(program, *args, success=False)
            (cli / f'{name}-{program}.log').write_bytes(result.stderr)
    sample = read(cases[0])
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recordings': len(cases), 'desktop_perspectives': sum(len(row['frames_sha256']) for row in frames.values()),
        'checkpoints': sum(len(row['frames_sha256']) // 2 for row in frames.values()),
        'private_surveil_choices': sum(row['private_surveil_choices'] for row in frames.values()),
        'desktop_explicit_inspections': len(cases), 'rejected_by_both_cli_readers': sorted(mutations),
    }


def compare(rust, forge, xmage):
    def projections(folder):
        return {path.stem: read(path) for path in folder.glob('*.json')}

    expected = {f"{row['name']}-{seat}" for row in read(WINDOWS) for seat in SEATS}
    reference = projections(rust / 'projections')
    assert reference.keys() == expected
    report = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert not (run / 'project-source.status').read_bytes()
        native_commit, native_tree = (run / 'project.revision').read_text().splitlines()
        assert subprocess.check_output(
            ['git', 'rev-parse', native_commit + '^{tree}'], cwd=ROOT, text=True
        ).strip() == native_tree
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        scope = ROOT / 'tools/consider'
        assert sha(run / 'adapter.java') == sha(scope / engine / 'MagicAiConsiderTest.java')
        assert (run / 'runner.sha256').read_text().split()[0] == sha(scope / 'run-native.sh')
        pin = (run / 'revision').read_text().strip()
        assert pin == read(PINS)[engine]['revision']
        cases = [case for xml in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(xml).iter('testcase')]
        assert all(case.find(tag) is None for case in cases for tag in ('failure', 'error', 'skipped'))
        authored = [case for case in cases if case.get('classname').endswith('.MagicAiConsiderTest')]
        originals = [case for case in cases if case not in authored]
        assert len(authored) == len(expected)
        assert Counter(case.get('classname').rsplit('.', 1)[-1] for case in originals) == NATIVE[engine]
        native = projections(run / 'projection')
        assert native.keys() == expected

        outcomes, cleanup, differences = {}, {}, {}
        for name, full in sorted(native.items()):
            actual = {**full, 'final': dict(full['final'])}
            wanted = reference[name]
            if 'terminal_cleanup' in actual:
                residue = actual.pop('terminal_cleanup')
                assert engine == 'xmage' and wanted['final']['opponent_won']
                assert residue['empty_draw'] and residue['stack_size_before_loss'] == 0 and residue['caster_left']
                assert actual['final']['graveyards'][0] == []
                cleanup[name] = {'before_loss': residue, 'after_loss': full['final']}
                actual['final']['graveyards'] = [residue['graveyard_before_loss'], actual['final']['graveyards'][1]]
            if actual == wanted:
                outcomes[name] = wanted
            else:
                differences[name] = {'rust': wanted, engine: actual}
        if engine == 'xmage':
            assert cleanup.keys() == {name for name in expected if reference[name]['final']['opponent_won']}
        report[engine] = {
            'revision': pin, 'project_commit': native_commit, 'project_tree': native_tree,
            'archive_sha256': (run / 'archive.sha256').read_text().strip(),
            'authored_windows': len(authored),
            'originals_passed': sorted(f"{case.get('classname')}#{case.get('name')}" for case in originals),
            'matched_windows': outcomes, 'terminal_cleanup': cleanup, 'differences': differences,
        }
    return report


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for command, args in [('roster', ('before', 'after')), ('development', ('run', 'binary')),
                          ('replays', ('run', 'binaries')), ('compare', ('rust', 'forge', 'xmage'))]:
        call = sub.add_parser(command)
        for arg in (*args, 'out'):
            call.add_argument(arg, type=Path)
    args = cli.parse_args()
    if args.task == 'roster':
        result = roster(args.before, args.after)
    elif args.task == 'development':
        result = development(args.run, args.binary)
    elif args.task == 'replays':
        result = replays(args.run, args.binaries)
    else:
        result = compare(args.rust, args.forge, args.xmage)
    write(args.out, result)
    if args.task == 'compare' and any(row['differences'] for row in result.values()):
        sys.exit(f'Pinned engine comparison differed. See {args.out}')
