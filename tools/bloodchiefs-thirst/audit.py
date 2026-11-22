"""Bind Bloodchief's Thirst to frozen Oracle and roster inputs and compare native windows."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'e99e46684ab76559b3cc7e0b7799681fd8ea34d9'
ORACLE_ID = '4236851b-5366-43a1-bde4-f525b4fbcbce'
NAME = "Bloodchief's Thirst"
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/bloodchiefs-thirst/windows.json'
FAMILY = 'crates/mtg-cards/src/spells_tokens_family.rs'
RULE_NUMBERS = (
    '115.1a', '117.1a', '118.8a', '118.8b', '118.8d', '118.9d', '202.3',
    '202.3a', '202.3b', '202.3e', '400.7', '601.2b', '601.2c', '601.2e',
    '601.2f', '601.2g', '601.2h', '608.2b', '613.1d', '614.1a', '614.8',
    '701.8a', '701.8c', '702.11b', '702.12b', '702.21a', '702.33a',
    '702.33d', '702.33e', '702.33g', '707.2', '707.10', '707.10c', '707.12',
)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def identity(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][ORACLE_ID]
    owner = backlog['identities'][ORACLE_ID]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not owner['semantic_references']
    assert frozen['keywords'] == ['Kicker'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == ORACLE_ID and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clauses = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = hash_bytes(line)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled and len(compiled) == 178
    live = build()
    literal = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert literal[NAME] == ORACLE_ID and len(literal) == 175
    assert registrations((ROOT / FAMILY).read_text()) == registrations(git('show', f'{BASE}:{FAMILY}')) | {NAME}
    assert set(compiled) - literal.keys() == {'Rough', 'Tumble', 'Veil of Summer'}
    selected = set(pool['selected_card_ids'])
    compiled_names = set(compiled)
    selected_compiled = {
        card for card in selected
        if compiled_names.intersection([pool['matrix'][card]['name'],
                                        *(face['name'] for face in pool['matrix'][card]['faces'])])
    }
    selected_literal = selected.intersection(literal.values())
    assert selected_compiled - selected_literal == {pool['name_resolution']['veil of summer']}
    assert selected_literal <= selected_compiled
    before = selected_compiled - {ORACLE_ID}
    counts = {'base': Counter(), 'with_thirst': Counter()}
    copies = Counter()
    usage = set()
    completed = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = set(variant['main']) | set(variant['sideboard'])
        missing = members - before
        remaining = members - selected_compiled
        assert (missing == {ORACLE_ID}) == (members - (selected_literal - {ORACLE_ID}) == {ORACLE_ID})
        assert bool(remaining) == bool(members - selected_literal)
        counts['base'][len(missing)] += 1
        counts['with_thirst'][len(remaining)] += 1
        if ORACLE_ID in members:
            usage.add(key)
            copies.update({zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')})
        if missing == {ORACLE_ID}:
            archetypes = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
            assert archetypes == ['Dimir Tempo'] and not admission[key]['play_accepted']
            completed[key] = {
                'archetype': archetypes[0],
                'copies': {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')},
                'missing_definitions': {'base': sorted(missing), 'with_thirst': sorted(remaining)},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert usage == set(frozen['source_list_usage'])
    assert len(pool['variants']) == 1595 and len(selected) == 745
    assert counts['base'][0] == 182 and counts['with_thirst'][0] == 188
    assert len(completed) == 6 and len(usage) == 17 and copies == {'main': 1, 'sideboard': 21}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, owner['ticket'], binding['path'], WINDOWS, ENGINES}
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'identity': ORACLE_ID,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogue_sha256': sha(catalogue),
        'turn_definitions': {'compiled': [len(compiled) - 1, len(compiled)],
                             'literal_source_scanner': [len(literal) - 1, len(literal)]},
        'compiled_names_missing_from_source_scanner': sorted(compiled_names - literal.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {'compiled': [len(before), len(selected_compiled)],
                                 'literal_source_scanner': [len(selected_literal) - 1, len(selected_literal)]},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': len(usage),
        'variants_completed_by_thirst': completed,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    names = {f'{window["name"]}-{seat}' for window in read(WINDOWS) for seat in ('One', 'Two')}
    directories = {'rust': rust}
    revisions = {}
    for engine, output in [('forge', forge), ('xmage', xmage)]:
        revision = (output / 'revision').read_text().strip()
        assert revision == pins[engine]['revision']
        assert (output / 'exit').read_text().strip() == '0'
        assert (output / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        directories[engine] = output / 'projection'
        revisions[engine] = revision
    for directory in directories.values():
        assert {file.stem for file in directory.glob('*.json')} == names
    comparisons = {}
    for name in sorted(names):
        paths = {engine: directory / f'{name}.json' for engine, directory in directories.items()}
        projected = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
        for engine in revisions:
            assert projected[engine] == projected['rust'], (name, engine, projected)
        comparisons[name] = {
            'checkpoints': projected['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in paths.items()},
        }
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'reference_revisions': revisions,
        'windows_with_seats': len(names),
        'native_comparisons_matched': len(names) * len(revisions),
        'comparisons': comparisons,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest='mode', required=True)
    for mode, arguments in [('identity', ('catalogue', 'output')),
                            ('compare', ('rust', 'forge', 'xmage', 'output'))]:
        command = modes.add_parser(mode)
        for argument in arguments:
            command.add_argument(argument, type=Path)
    args = parser.parse_args()
    result = (identity(args.catalogue) if args.mode == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write('\n')
