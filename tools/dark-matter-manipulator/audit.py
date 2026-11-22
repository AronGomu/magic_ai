"""Bind frozen Oracle and roster inputs to the compiled turn catalogues."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = 'dcc083ca2eb9b8a0380c389406aab8886632aa10'
CARD = 'Dark Matter Manipulator'
IDENTITY = '6a3862f0-8dfc-4ac9-8eb9-faefcad685d4'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/dark-matter-manipulator/windows.json'
SEATS = ('One', 'Two')
RULE_NUMBERS = (
    '104.3c', '109.5', '113.6', '113.7a', '202.2', '202.3', '302.1', '400.7',
    '601.2f', '601.2g', '601.2h', '603.3a', '603.6a', '604.2', '611.3a', '611.3b',
    '613.1f', '613.4c', '614.1a', '701.17a', '701.17b', '701.17c',
)


def compiled_names(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def audit(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['deck_limit_exception'] and frozen['keywords'] == ['Mill']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert not oracle.get('all_parts') and frozen['oracle_object_hash'] in (ROOT / row['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    clauses = frozen['ability_review']
    assert {clause['oracle_text'] for clause in clauses} == set(face['oracle_text'].splitlines())
    assert all(clause['face'] == 0 and clause['exception_review'] is None for clause in clauses)
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    catalogues = {'base': compiled_names(before), 'with_manipulator': compiled_names(after)}
    assert [len(names) for names in catalogues.values()] == [184, 185]
    assert catalogues['with_manipulator'] == catalogues['base'] | {CARD} and CARD not in catalogues['base']
    live = build()
    literal = {card['name'] for card in live['cards'] if card['definition_registered']}
    assert CARD in literal and len(literal) == 182
    compiled_only = catalogues['with_manipulator'] - literal
    assert compiled_only == {'Rough', 'Tumble', 'Veil of Summer'} and literal <= catalogues['with_manipulator']

    selected = set(pool['selected_card_ids'])

    def registered(names):
        return {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    matched = {stage: registered(names) for stage, names in catalogues.items()}
    assert [len(ids) for ids in matched.values()] == [138, 139]
    assert matched['with_manipulator'] == matched['base'] | {IDENTITY} and IDENTITY not in matched['base']
    literal_ids = registered(literal)
    assert matched['with_manipulator'] - literal_ids == {pool['name_resolution']['veil of summer']}
    assert literal_ids <= matched['with_manipulator']

    dependencies = {name: pool['name_resolution'][name.casefold()] for name in ('Dryad Arbor', 'Hogaak, Arisen Necropolis')}
    grouped_gaps = set(dependencies.values()) | {IDENTITY}
    counts = {stage: Counter() for stage in matched}
    affected = {}
    completed = {}
    cohort = []
    copies = Counter()
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - definitions for stage, definitions in matched.items()}
        for stage, remaining in gaps.items():
            counts[stage][len(remaining)] += 1
        assert bool(gaps['with_manipulator']) == bool(members - literal_ids)
        if IDENTITY not in members:
            continue
        quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(quantity)
        assert not admission[key]['play_accepted']
        affected[key] = {
            'copies': quantity,
            'missing_definition_counts': {stage: len(ids) for stage, ids in gaps.items()},
            'play_accepted': admission[key]['play_accepted'],
        }
        if gaps['base'] == {IDENTITY}:
            assert key in backlog['decks']['Dimir Tempo']['variants'] and quantity == {'main': 1, 'sideboard': 1}
            completed[key] = {'archetype': 'Dimir Tempo', **affected[key]}
        if gaps['base'] == grouped_gaps:
            assert key in backlog['decks']['Hogaak Tempo']['variants']
            cohort.append(key)

    assert affected.keys() == set(frozen['source_list_usage'])
    assert len(pool['variants']) == 1595 and len(selected) == 745
    assert [counts[stage][0] for stage in matched] == [205, 206]
    assert len(completed) == 1 and len(cohort) == 71 and len(affected) == 141
    assert copies == {'main': 560, 'sideboard': 1}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, row['ticket'], binding['path'], ENGINES, WINDOWS}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'oracle_id': IDENTITY,
        'owner_ticket': row['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': clauses,
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_manipulator': sha(after)},
        'turn_definitions': {stage: len(names) for stage, names in catalogues.items()},
        'literal_source_scanner': {
            'definitions': {'base': len(literal) - 1, 'with_manipulator': len(literal)},
            'selected_definitions': {'base': len(literal_ids) - 1, 'with_manipulator': len(literal_ids)},
            'compiled_names_missed': sorted(compiled_only),
        },
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(ids) for stage, ids in matched.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'newly_definition_complete_variants': completed,
        'remaining_hogaak_tempo_cohort': {'missing_definitions': dependencies, 'variants': sorted(cohort)},
        'qualification_granted': False,
    }


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    for argument in ('before', 'after', 'output'):
        cli.add_argument(argument, type=Path)
    args = cli.parse_args()
    result = audit(args.before, args.after)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(json.dumps({key: result[key] for key in ('turn_definitions', 'selected_definitions', 'definition_complete_variants')}))
