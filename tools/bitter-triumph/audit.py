"""Bind Bitter Triumph to the frozen identity and measure its compiled A01 roster delta."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '16c7cb1c71ca044ed1f3bf38941ce572502c44af'
CARD = 'Bitter Triumph'
IDENTITY = '776341cb-d2ec-423f-9250-92dc8bd8d503'
FAMILY = 'crates/mtg-cards/src/spells_tokens_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/bitter-triumph/windows.json'
RULE_NUMBERS = (
    '115.1a', '117.1a', '118.3', '118.3b', '118.8', '118.8a', '118.8d',
    '118.9d', '202.3', '400.7', '601.2a', '601.2b', '601.2c', '601.2f',
    '601.2g', '601.2h', '608.2b', '613.1d', '614.6', '701.8a', '701.8c',
    '701.9a', '701.19a', '702.11d', '702.12b', '704.5a', '707.10',
)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def names(path):
    rows = path.read_text().splitlines()
    assert rows == sorted(set(rows))
    return set(rows)


def audit(before, after):
    git('diff', '--exit-code', BASE, '--', 'data', 'tickets', 'docs/baselines', 'docs/r01',
        'docs/s02-selected-pool',
        'docs/coverage', ':(exclude)docs/coverage/c03/bitter-triumph/**')
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not owner['semantic_references']
    assert not frozen['keyword_rule_bindings'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    face, = frozen['faces']
    clauses = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert [clause['oracle_text'] for clause in clauses] == face['oracle_text'].splitlines()
    assert all(clause['face'] == 0 for clause in clauses)
    ticket = (ROOT / owner['ticket']).read_text()
    assert binding['object_sha256'] in ticket and all(c['paragraph_id'] in ticket for c in clauses)
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(paragraph).hexdigest()

    compiled = {'base': names(before), 'with_bitter_triumph': names(after)}
    assert [len(values) for values in compiled.values()] == [181, 182]
    assert CARD not in compiled['base'] and compiled['with_bitter_triumph'] == compiled['base'] | {CARD}
    live = build()
    literal = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert literal[CARD] == IDENTITY and len(literal) == 179
    for path in live['inputs']:
        if path.endswith('.rs'):
            added = {CARD} if path == FAMILY else set()
            assert registrations((ROOT / path).read_text()) == registrations(git('show', f'{BASE}:{path}')) | added
    missed = compiled['with_bitter_triumph'] - literal.keys()
    assert missed == {'Rough', 'Tumble', 'Veil of Summer'}
    assert literal.keys() <= compiled['with_bitter_triumph']
    literal_names = json.dumps(sorted(literal), separators=(',', ':'), ensure_ascii=False).encode()

    matrix = pool['matrix']
    selected = set(pool['selected_card_ids'])
    matches = {}
    for stage, catalogue in compiled.items():
        matches[stage] = {oid for oid in selected if catalogue.intersection(
            [matrix[oid]['name'], *(face['name'] for face in matrix[oid]['faces'])])}
    assert [len(values) for values in matches.values()] == [135, 136]
    assert matches['with_bitter_triumph'] - matches['base'] == {IDENTITY}
    literal_selected = selected.intersection(literal.values())
    assert matches['with_bitter_triumph'] - literal_selected == {pool['name_resolution']['veil of summer']}

    counts = {stage: Counter() for stage in matches}
    usage, completed = {}, {}
    copies = Counter()
    for key, variant in sorted(pool['variants'].items()):
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - registered for stage, registered in matches.items()}
        for stage, remaining in gaps.items():
            counts[stage][len(remaining)] += 1
        assert bool(gaps['with_bitter_triumph']) == bool(members - literal_selected)
        if IDENTITY not in members:
            continue
        assert admission[key]['resolved'] == variant and admission[key]['scope_accepted']
        variant_copies = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(variant_copies)
        usage[key] = {
            'copies': variant_copies,
            'archetype': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
            'remaining_definition_names': sorted(matrix[oid]['name'] for oid in gaps['with_bitter_triumph']),
            'play_accepted': admission[key]['play_accepted'],
        }
        assert not usage[key]['play_accepted']
        if gaps['base'] == {IDENTITY}:
            completed[key] = usage[key]
    assert set(usage) == set(frozen['source_list_usage'])
    assert len(usage) == 35 and copies == {'main': 8, 'sideboard': 38}
    assert len(selected) == 745 and len(pool['variants']) == 1595
    assert [count[0] for count in counts.values()] == [198, 200] and len(completed) == 2
    assert all(variant['archetype'] == ['Dimir Tempo'] and
               variant['copies'] == {'main': 0, 'sideboard': 1} for variant in completed.values())
    inputs = set(live['inputs']) | {
        POOL, ADMISSION, BACKLOG, RULES, owner['ticket'], binding['path'],
        WINDOWS, 'data/reference-engines.json',
    }
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'identity': IDENTITY,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': clauses,
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_bitter_triumph': sha(after)},
        'turn_definitions': {stage: len(values) for stage, values in compiled.items()},
        'literal_source_scanner': {'before': len(literal) - 1, 'after': len(literal),
                                   'membership_sha256': sha256(literal_names).hexdigest()},
        'compiled_names_missing_from_source_scanner': sorted(missed),
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(values) for stage, values in matches.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': len(usage),
        'variants_completed_by_bitter_triumph': completed,
        'bitter_triumph_variants': usage,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ('before', 'after', 'output'):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    with args.output.open('x') as output:
        json.dump(audit(args.before, args.after), output, indent=2, sort_keys=True)
        output.write('\n')
