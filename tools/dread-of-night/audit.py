"""Bind Dread of Night to the freeze and compare the authored native windows."""

import argparse
from collections import Counter
import hashlib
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

BASE = '4add8a7645388ea93583684c84469721d145c92f'
CARD = 'Dread of Night'
ORACLE_ID = 'b431a73b-cf4c-4154-810f-82b7c6099e66'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/dread-of-night/windows.json'
SEATS = ('One', 'Two')
ADAPTER = 'MagicAiDreadOfNightTest'
ORIGINALS = {
    'forge': {'endlessMandatoryTriggersDrawTheGame'},
    'xmage': {'testColorSet', 'testColorReset', 'testColorOverwrite',
              'test_DaxosGotBoostAndWithPTLose', 'testUrborgWithAnimateLandAndOvinize'},
}
RULE_NUMBERS = ('105.3', '109.2', '115.10a', '117.1a', '117.3b', '202.2', '202.2c', '202.2f',
                '202.3', '303.1', '400.7', '603.10a', '604.1', '611.3a', '611.3b', '613.1d',
                '613.1e', '613.4b', '613.4c', '700.4', '701.8b', '702.11b', '702.12b',
                '704.3', '704.5d', '704.5f')


def compiled(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + '\n')


def roster(before, after):
    old, current = compiled(before), compiled(after)
    assert current == old | {CARD} and CARD not in old
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][ORACLE_ID]
    owner = backlog['identities'][ORACLE_ID]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not frozen['deck_limit_exception']
    assert not frozen['keywords'] and not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle, = (card for card in read_cards(ROOT / binding['path'])
               if card.get('oracle_id') == ORACLE_ID and binding['uri'].endswith('/' + card['id']))
    assert hashlib.sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face == frozen['oracle_definition']
    assert not oracle.get('all_parts')
    clause, = frozen['ability_review']
    exact, = ((entry['paragraph_id'], use['exact']) for entry in read(PARAGRAPHS)
              for use in entry['uses'] if use['oracle_id'] == ORACLE_ID)
    assert exact == (clause['paragraph_id'], clause['oracle_text'])
    assert exact[1] == face['oracle_text'] == 'White creatures get -1/-1.'
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rules_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rules_hashes[number] = hashlib.sha256(line).hexdigest()

    live = build()
    registered = {row['name'] for row in live['cards'] if row['definition_registered']}
    card, = (row for row in live['cards'] if row['name'] == CARD)
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [ORACLE_ID]
    assert not card['whole_card_or_deck_certified']
    assert registered <= current and current - registered == {'Veil of Summer', 'Rough', 'Tumble'}

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(f['name'] for f in pool['matrix'][key]['faces'])])}

    old_ids, current_ids = selected(old), selected(current)
    assert current_ids == old_ids | {ORACLE_ID} and ORACLE_ID not in old_ids
    histograms = [Counter(), Counter()]
    copies = Counter()
    affected, complete = {}, {}
    assert pool['variants'] == backlog['variants']
    for key, variant in pool['variants'].items():
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_ids, members - current_ids
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if ORACLE_ID in members:
            count = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
            copies.update(count)
            assert not admission[key]['play_accepted']
            archetypes = sorted(name for name, deck in backlog['decks'].items() if key in deck['variants'])
            affected[key] = {'copies': count, 'archetypes': archetypes, 'play_accepted': False,
                             'remaining_before': sorted(prior), 'remaining_after': sorted(later)}
            if not later:
                assert prior == {ORACLE_ID}
                complete[key] = archetypes
    assert affected.keys() == set(frozen['source_list_usage'])
    assert len(complete) == histograms[1][0] - histograms[0][0] == 3
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                   owner['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'identity': ORACLE_ID,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': clause,
        'rules_paragraphs_sha256': rules_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_ids), 'current': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'missing_definition_histograms': {'base': histograms[0], 'current': histograms[1]},
        'new_definition_complete_variants': complete,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'qualification_granted': False,
    }


def development(run, binary):
    output = run / 'development-variants'
    output.mkdir()
    audit = read(run / 'identity-a01.json')
    pool = read(POOL)
    names = compiled(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    summary = {}
    for key in audit['new_definition_complete_variants']:
        deck = {}
        for zone, cards in pool['variants'][key].items():
            deck[zone] = {}
            for identity, count in cards.items():
                row = pool['matrix'][identity]
                name = row['name'] if row['name'] in names else row['faces'][0]['name']
                assert name in names and name not in deck[zone], (key, name)
                deck[zone][name] = count
        assert deck['sideboard'][CARD] == audit['affected_variants'][key]['copies']['sideboard']
        config['setup']['decks'] = [deck, deck]
        fixture = output / f'{key}.json'
        write(fixture, config)
        result = subprocess.run([binary, '--check-development', fixture], capture_output=True, timeout=20)
        (output / f'{key}.stdout').write_bytes(result.stdout)
        (output / f'{key}.stderr').write_bytes(result.stderr)
        digest = sha(fixture)
        assert result.returncode == 0 and f'worker was reaped (fixture SHA-256 {digest})'.encode() in result.stdout
        summary[key] = {'fixture_sha256': digest, 'exit': result.returncode,
                        'development_deck_slots_validated': 2, 'production_play_accepted': False}
    write(output / 'summary.json', summary)
    print(f'{len(summary)} development variants validated in both deck slots')


def differences(rust, native, path=''):
    if isinstance(rust, dict) and isinstance(native, dict) and rust.keys() == native.keys():
        return {field: row for key, value in rust.items()
                for field, row in differences(value, native[key], f'{path}.{key}').items()}
    if isinstance(rust, list) and isinstance(native, list) and len(rust) == len(native):
        return {field: row for i, (a, b) in enumerate(zip(rust, native))
                for field, row in differences(a, b, f'{path}.{i}').items()}
    return {} if rust == native else {path.lstrip('.'): {'rust': rust, 'native': native}}


def compare(rust, forge, xmage):
    names = {f'{window["name"]}-{seat}' for window in read(WINDOWS) for seat in SEATS}
    project = (rust / 'project.revision').read_bytes()
    assert not (rust / 'project-source.status').read_bytes()
    rust_states = {path.stem: read(path) for path in (rust / 'projections').glob('*.json')}
    assert rust_states.keys() == names
    result = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        pin = read(PINS)[engine]['revision']
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'project.revision').read_bytes() == project
        assert not (run / 'project-source.status').read_bytes()
        assert (run / 'revision').read_text().strip() == pin
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / f'tools/dread-of-night/{engine}/{ADAPTER}.java')
        assert not (run / 'direct-originals.log').read_bytes()
        native = {path.stem: read(path) for path in (run / 'projection').glob('*.json')}
        assert native.keys() == names
        cases = [case for report in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        adapters = [case for case in cases if case.get('classname').endswith(f'.{ADAPTER}')]
        originals = [case for case in cases if case not in adapters]
        assert len(adapters) == len(names)
        assert {case.get('name') for case in originals} == ORIGINALS[engine]
        assert not any(case.findall(tag) for case in cases for tag in ('failure', 'error', 'skipped'))
        delta = {name: differences(rust_states[name], native[name]) for name in sorted(names)}
        result[engine] = {
            'pin': pin,
            'authored_windows': len(names),
            'unchanged_originals_passed': sorted(f"{c.get('classname')}#{c.get('name')}" for c in originals),
            'exact_matches': [name for name, changes in delta.items() if not changes],
            'differences': {name: changes for name, changes in delta.items() if changes},
        }
    return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    tasks = parser.add_subparsers(dest='task', required=True)
    for task, arguments in [('identity', ('before', 'after', 'out')),
                            ('development', ('run', 'binary')),
                            ('compare', ('rust', 'forge', 'xmage', 'out'))]:
        sub = tasks.add_parser(task)
        for name in arguments:
            sub.add_argument(name, type=Path)
    args = parser.parse_args()
    if args.task == 'identity':
        write(args.out, roster(args.before, args.after))
    elif args.task == 'development':
        development(args.run, args.binary.resolve())
    else:
        write(args.out, compare(args.rust, args.forge, args.xmage))
