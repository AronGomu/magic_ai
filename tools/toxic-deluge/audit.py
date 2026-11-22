"""Bind Toxic Deluge to the frozen roster and compare its paired projections."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'b99c940bd7ec4a40dd11e32ad00b0b9ed7e115f4'
NAME = 'Toxic Deluge'
CARD = 'afaef788-34d1-460b-b884-9d7ae6ddeb18'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/toxic-deluge/windows.json'
RULE_NUMBERS = (
    '107.3a', '107.3b', '118.8', '118.8d', '119.4', '119.4b', '202.3', '307.1',
    '400.7', '514.2', '601.2b', '601.2f', '601.2g', '601.2h', '611.2a', '611.2c',
    '613.4c', '701.5a', '704.3', '704.5a', '704.5f', '707.10',
)


def roster(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][CARD]
    owner = backlog['identities'][CARD]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == CARD and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clauses = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert sorted(set(compiled)) == compiled and NAME in compiled and len(compiled) == 176
    live = build()
    scanned = {row['name']: row for row in live['cards'] if row['definition_registered']}
    assert scanned[NAME]['oracle_id'] == CARD and not scanned[NAME]['whole_card_or_deck_certified']
    selected = set(pool['selected_card_ids'])
    assert len(selected) == 745
    names = set(compiled)

    def covered(registrations):
        return {card for card in selected if registrations.intersection(
            [pool['matrix'][card]['name'], pool['matrix'][card]['faces'][0]['name']])}

    present = covered(names)
    scanned_identities = covered(set(scanned))
    assert CARD in present & scanned_identities
    assert (len(present), len(scanned_identities)) == (130, 129)
    assert {pool['matrix'][card]['name'] for card in present - scanned_identities} == {'Veil of Summer'}
    base = present - {CARD}
    gaps_before, gaps_after, copies = Counter(), Counter(), Counter()
    affected, completed = {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = set(variant['main']) | set(variant['sideboard'])
        before, after = members - base, members - present
        gaps_before[len(before)] += 1
        gaps_after[len(after)] += 1
        if CARD in members:
            usage = {zone: variant[zone].get(CARD, 0) for zone in ('main', 'sideboard')}
            copies.update(usage)
            affected[key] = {
                'copies': usage,
                'missing_before': sorted(before),
                'missing_after': sorted(after),
            }
        if before == {CARD}:
            assert not after and not admission[key]['play_accepted']
            completed[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': affected[key]['copies'],
                'play_accepted': admission[key]['play_accepted'],
            }
    assert len(pool['variants']) == 1595
    assert set(affected) == set(frozen['source_list_usage'])
    assert (gaps_before[0], gaps_after[0], len(completed)) == (162, 170, 8)
    paths = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, ENGINES, WINDOWS, owner['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'identity': CARD,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(paths)},
        'rules_paragraphs_sha256': paragraphs,
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': {'base': len(compiled) - 1, 'with_deluge': len(compiled)},
        'compiled_names_missing_from_source_scanner': sorted(names - scanned.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {'base': len(base), 'with_deluge': len(present)},
        'selected_definitions_scanned': {'base': len(scanned_identities) - 1, 'with_deluge': len(scanned_identities)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': gaps_before[0], 'with_deluge': gaps_after[0]},
        'variant_counts_by_missing_identities': {'base': gaps_before, 'with_deluge': gaps_after},
        'copies_by_zone': dict(copies),
        'affected_variants': len(affected),
        'completed_variants': completed,
        'affected_variant_gaps': affected,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    engines = {'forge': forge, 'xmage': xmage}
    names = {f'{row["name"]}-{seat}' for row in read(WINDOWS) for seat in ('One', 'Two')}
    directories = {'rust': rust}
    for engine, directory in engines.items():
        assert (directory / 'exit').read_text().strip() == '0'
        assert (directory / 'revision').read_text().strip() == pins[engine]['revision']
        assert (directory / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        directories[engine] = directory / 'projection'
    for directory in directories.values():
        assert {path.stem for path in directory.glob('*.json')} == names
    comparisons = {}
    for name in sorted(names):
        sources = {engine: directory / f'{name}.json' for engine, directory in directories.items()}
        values = {engine: json.loads(path.read_bytes()) for engine, path in sources.items()}
        for engine in engines:
            assert values[engine] == values['rust'], (name, engine, values)
        comparisons[name] = {
            'checkpoints': values['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in sources.items()},
        }
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'reference_revisions': {engine: pins[engine]['revision'] for engine in engines},
        'seat_windows': len(names),
        'native_comparisons_matched': len(names) * len(engines),
        'comparisons': comparisons,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='mode', required=True)
    census = commands.add_parser('roster')
    for argument in ('catalogue', 'output'):
        census.add_argument(argument, type=Path)
    paired = commands.add_parser('compare')
    for argument in ('rust', 'forge', 'xmage', 'output'):
        paired.add_argument(argument, type=Path)
    args = parser.parse_args()
    outcome = roster(args.catalogue) if args.mode == 'roster' else compare(args.rust, args.forge, args.xmage)
    with args.output.open('x') as output:
        json.dump(outcome, output, ensure_ascii=False, indent=2, sort_keys=True)
        output.write('\n')
