"""Bind Massacre's two frozen clauses and measure its exact A01 roster reach."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = '4c4309d4750169890ec1e48eda4231295253a6d9'
NAME = 'Massacre'
IDENTITY = 'ce1866e9-28de-4bcc-9999-11958e6c13a6'
REGISTRY = 'crates/mtg-cards/src/spells_tokens_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('115.1a', '118.9a', '118.9b', '118.9c', '118.9d', '202.3',
                '205.3i', '305.6', '305.7', '307.1', '400.7', '514.2',
                '601.2b', '601.2f', '601.2g', '601.2h', '608.2c', '608.2n',
                '611.2a', '611.2c', '613.4c', '704.3', '704.5f')


def audit(catalogue):
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            before = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            added = {NAME} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(before) | added, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets/parallel-implementation',
         'docs/coverage', 'docs/baselines', 'docs/r01',
         ':(exclude)docs/coverage/c03/massacre/**'],
        cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert identity == owner['frozen_matrix'] and identity['deck_selected']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    clauses = {clause['oracle_text']: clause for clause in identity['ability_review']}
    assert {key: oracle[key] for key in face} == face
    texts = face['oracle_text'].splitlines()
    assert len(texts) == len(clauses) == 2 and set(texts) == clauses.keys()
    assert not identity['deck_limit_exception'] and not identity['keyword_rule_bindings']
    assert not owner['semantic_references']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    source_rows = {card['name']: card for card in live['cards'] if card['definition_registered']}
    assert source_rows[NAME]['oracle_id'] == IDENTITY
    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    after = {
        oid for oid in selected
        if {pool['matrix'][oid]['name'], pool['matrix'][oid]['faces'][0]['name']} & names
    }
    assert IDENTITY in after
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    affected_gaps = Counter()
    gap_groups = defaultdict(list)
    usage = {}
    for key, variant in pool['variants'].items():
        members = set(variant['main']) | set(variant['sideboard'])
        prior, current = members - before, members - after
        gaps[0][len(prior)] += 1
        gaps[1][len(current)] += 1
        if IDENTITY in members:
            affected_gaps[len(prior)] += 1
            gap_groups[tuple(sorted(current))].append(key)
            usage[key] = {
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_definitions': [len(prior), len(current)],
                'remaining_identities': sorted(current),
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(identity['source_list_usage'])
    assert all(not variant['play_accepted'] for variant in usage.values())
    largest_gap_set, largest_group = max(gap_groups.items(), key=lambda group: len(group[1]))
    assert affected_gaps[4] == 2 and len(largest_gap_set) == 5 and len(largest_group) == 42
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clauses[text][key] for key in ('face', 'paragraph_id', 'oracle_text')}
                    for text in texts],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'definition_basis': 'Compiled turn catalogue matched to the canonical or front-face frozen name',
        'compiled_turn_definitions': [len(compiled) - 1, len(compiled)],
        'compiled_names_missing_from_source_scanner': sorted(names - source_rows.keys()),
        'source_scanner_names_missing_from_compiled': sorted(source_rows.keys() - names),
        'stages': ['base', 'with_massacre'],
        'selected_identities': len(selected),
        'selected_definitions': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities': gaps,
        'affected_variant_counts_by_prior_missing_identities': affected_gaps,
        'copies_by_zone': {
            zone: sum(row['copies'][zone] for row in usage.values())
            for zone in ('main', 'sideboard')
        },
        'nearest_affected_variants': sorted(key for key, row in usage.items()
                                            if row['missing_definitions'][0] == 4),
        'largest_affected_gap_group': {
            'missing_definitions': [len(largest_gap_set) + 1, len(largest_gap_set)],
            'remaining_cards': sorted(pool['matrix'][oid]['name'] for oid in largest_gap_set),
            'variants': sorted(largest_group),
        },
        'affected_variants': usage,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = audit(args.catalogue)
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True) + '\n')
