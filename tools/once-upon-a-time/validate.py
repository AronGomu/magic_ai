"""Verify Once Upon a Time against its frozen identity, native engines, and strict readers."""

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

BASE = '631a1715128c1fbb76a505650432ef8789637388'
NAME = 'Once Upon a Time'
IDENTITY = 'd00ade82-caab-43c6-9756-6e9e6edfc519'
ENGINEER = 'df130616-8efe-42ed-a7f0-b58bef3f11c4'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/once-upon-a-time/windows.json'
SEATS = ('One', 'Two')
RULE_NUMBERS = ('113.6d', '115.10a', '117.1a', '118.9a', '118.9b', '118.9c', '118.9d',
                '121.5', '202.3', '305.1', '400.2', '400.7', '401.2', '601.2b',
                '601.2f', '601.2h', '601.2i', '608.2c', '608.2d', '609.3',
                '701.20a', '701.20e', '701.24a', '707.10')


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face and not oracle.get('all_parts')
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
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
    assert (len(old_selected), len(current_selected), len(pool['selected_card_ids'])) == (150, 151, 745)
    histograms = [Counter(), Counter()]
    affected, complete, engineer_only = {}, {}, []
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_selected, members - current_selected
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY in members:
            assert not admission[key]['play_accepted']
            counts = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            affected[key] = {'copies': counts, 'missing_after': sorted(later)}
            if not later:
                assert prior == {IDENTITY}
                complete[key] = sorted(name for name, deck in backlog['decks'].items() if key in deck['variants'])
            elif later == {ENGINEER}:
                assert prior == {IDENTITY, ENGINEER}
                engineer_only.append(key)
    assert [hist[0] for hist in histograms] == [334, 336] and len(pool['variants']) == 1595
    assert len(complete) == 2 and len(engineer_only) == 3
    assert affected.keys() == set(frozen['source_list_usage'])
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                   owner['ticket'], binding['path']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_selected), 'current': len(current_selected)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'new_definition_complete_variants': complete,
        'newly_missing_only_plague_engineer': sorted(engineer_only),
        'affected_variants': affected,
        'qualification_granted': False,
    }


def check_development(run, binary):
    pool = read(POOL)
    names = catalogue(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    def stock_name(identity):
        row = pool['matrix'][identity]
        return next(name for name in [row['name'], *(side['name'] for side in row['faces'])]
                    if name in names)

    output = run / 'development'
    output.mkdir()
    rows = {}
    for key in read(run / 'identity-a01.json')['new_definition_complete_variants']:
        frozen = pool['variants'][key]
        deck = {zone: {stock_name(card): count for card, count in frozen[zone].items()}
                for zone in ('main', 'sideboard')}
        assert all(len(deck[zone]) == len(frozen[zone]) for zone in deck)
        assert [sum(deck[zone].values()) for zone in ('main', 'sideboard')] == [60, 15]
        config['setup']['decks'] = [deck, deck]
        path = output / f'{key}.json'
        write(path, config)
        result = subprocess.run([binary.resolve(), '--check-development', path],
                                capture_output=True, text=True)
        path.with_suffix('.stdout').write_text(result.stdout)
        path.with_suffix('.stderr').write_text(result.stderr)
        assert result.returncode == 0, result.stderr
        assert f'worker was reaped (fixture SHA-256 {sha(path)})' in result.stdout
        rows[key] = {'fixture_sha256': sha(path), 'validated_deck_slots': 2,
                     'production_play_accepted': False}
    return rows


def compare(rust, forge, xmage):
    def projections(folder):
        return {path.stem: read(path) for path in folder.glob('*.json')}

    expected = {f"{row['name']}-{seat}" for row in read(WINDOWS) for seat in SEATS}
    reference = projections(rust / 'projections')
    assert reference.keys() == expected
    report = {'bottom_projection': 'Native bottom membership is compared with multiplicities. '
                                   'Raw permutations are retained. The Rust tape separately pins exact order.'}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert not (run / 'project-source.status').read_bytes()
        native_commit, native_tree = (run / 'project.revision').read_text().splitlines()
        rust_commit = (rust / 'project.revision').read_text().splitlines()[0]
        assert subprocess.check_output(
            ['git', 'rev-parse', native_commit + '^{tree}'], cwd=ROOT, text=True
        ).strip() == native_tree
        subprocess.run(
            ['git', 'diff', '--exit-code', native_commit, rust_commit, '--',
             'Cargo.toml', 'Cargo.lock', 'crates', 'data', WINDOWS,
             'tools/once-upon-a-time/run-native.sh', f'tools/once-upon-a-time/{engine}'],
            cwd=ROOT, check=True,
        )
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / 'tools/once-upon-a-time' / engine /
                                                'MagicAiOnceUponATimeTest.java')
        pin = (run / 'revision').read_text().strip()
        assert pin == read(PINS)[engine]['revision']
        cases = [case for xml in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(xml).iter('testcase')]
        assert all(case.find(tag) is None for case in cases for tag in ('failure', 'error', 'skipped'))
        authored = [case for case in cases if case.get('classname').endswith('.MagicAiOnceUponATimeTest')]
        originals = [f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in authored]
        assert len(authored) == len(expected)
        assert len(originals) == (2 if engine == 'xmage' else 0)

        native = projections(run / 'projection')
        assert native.keys() == expected
        differences, orders = {}, {}
        for key, actual in sorted(native.items()):
            want = reference[key]
            orders[key] = {'rust': want['final']['bottom_order'], engine: actual['final']['bottom_order']}
            projected = {**actual, 'final': {**actual['final'],
                         'bottom_order': sorted(actual['final']['bottom_order'])}}
            wanted = {**want, 'final': {**want['final'],
                      'bottom_order': sorted(want['final']['bottom_order'])}}
            if projected != wanted:
                differences[key] = {'rust': wanted, engine: projected}
        report[engine] = {
            'pin': pin, 'authored_windows': len(authored),
            'archive_sha256': (run / 'archive.sha256').read_text().split()[0],
            'originals_passed': sorted(originals),
            'matched_windows': sorted(expected - differences.keys()),
            'differences': differences, 'observed_bottom_orders': orders,
        }
    return report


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
        checkpoints = read(path)['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                game = json.loads(raw)
                assert game['verified'] and game['inspection'] is None
                frame = game['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for decision in (frame['previous_decision'], frame['next_decision']):
                    if decision and decision['actor'] != seat:
                        assert decision['action'] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
                assert b'"random_outcomes"' not in raw and b'"bottom_order"' not in raw
                frames.append(sha256(raw).hexdigest())
        report = invoke('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect').stdout
        assert json.loads(report)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, frames

    cases = sorted((run / 'recordings').glob('*.json'))
    names = [row['name'] for row in read(WINDOWS)] + [
        'rust-off-turn', 'rust-countered', 'rust-stack-copy', 'rust-strict-tape', 'rust-seeded-opening']
    assert {path.stem for path in cases} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)
    fixture = run / 'recordings/rust-strict-tape-One.json'
    changed, invalid, missing, illegal, wrong_view = (read(fixture) for _ in range(5))
    changed['case']['random_outcomes'][-1] = 1
    invalid['case']['random_outcomes'][-1] = 2
    missing['case']['random_outcomes'].pop()
    illegal['case']['decisions'][-1]['action']['Resolve']['choice']['RevealAndKeep']['card'] = 2
    wrong_view['checkpoints'][-1]['observations'][1]['revealed_cards'] = ['Forest']
    mutations = {'changed-permutation': changed, 'out-of-range-index': invalid, 'missing-index': missing,
                 'ineligible-card': illegal, 'altered-seat-two-reveal': wrong_view}
    for label, mutation in mutations.items():
        path = cli / f'{label}.json'
        write(path, mutation)
        for program in ['mtg-runner', 'mtg-desktop']:
            args = ('rules-verify', path) if program == 'mtg-runner' else (path,)
            result = invoke(program, *args, success=False)
            (cli / f'{label}-{program}.log').write_bytes(result.stderr)
    sample = read(fixture)
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recordings': len(cases), 'checkpoints': sum(len(views) // 2 for views in frames.values()),
        'desktop_perspectives': sum(map(len, frames.values())), 'desktop_inspections': len(cases),
        'rejected_by_both_cli_readers': sorted(mutations),
    }


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for task, args in [('roster', ('before', 'after', 'out')),
                       ('compare', ('rust', 'forge', 'xmage', 'out')),
                       ('replays', ('run', 'binaries', 'out')),
                       ('development', ('run', 'binary', 'out'))]:
        command = sub.add_parser(task)
        for arg in args:
            command.add_argument(arg, type=Path)
    args = cli.parse_args()
    if args.task == 'roster':
        result = roster(args.before, args.after)
    elif args.task == 'compare':
        result = compare(args.rust, args.forge, args.xmage)
    elif args.task == 'replays':
        result = replays(args.run, args.binaries)
    else:
        result = check_development(args.run, args.binary)
    write(args.out, result)
    if args.task == 'compare' and any(result[engine]['differences'] for engine in ('forge', 'xmage')):
        sys.exit('Pinned engine comparison differed. See ' + str(args.out))
