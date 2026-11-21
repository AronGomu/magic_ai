"""Verify Bilbo's frozen identity and compare A01 registry coverage with c45c9275."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from counterbalance.audit import dependencies_block
from freeze_selected_pool import sha as hash_bytes

BASE = 'c45c9275b03889ec372d3b62404435cac8da3e66'
NAME = 'Bilbo, Thief in the Night'
IDENTITY = '72a9a85d-7cfc-4b3c-82db-9d35be6c0982'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/bilbo_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = (
    '101.2', '113.7a', '202.3', '400.7h', '508.1m', '601.2a', '601.2e',
    '601.2f', '601.2g', '601.2h', '601.3e', '603.2', '608.2b', '608.2g',
    '614.1a', '616.1e', '701.5a', '716.3d',
)


def audit():
    live = build()
    assert REGISTRY in live['inputs']
    assert registrations((ROOT / REGISTRY).read_text()) == {NAME}
    for path in live['inputs']:
        if path.endswith('.rs') and path != REGISTRY:
            original = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            assert registrations((ROOT / path).read_text()) == registrations(original)
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage',
         ':(exclude)docs/coverage/c03/bilbo/**'], cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    assert identity['deck_selected'] and not identity['deck_limit_exception']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + row['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts')
    assert {para['oracle_text'] for para in identity['ability_review']} == set(face['oracle_text'].splitlines())
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    affected = {}
    one_gap_before = {}
    for variant_id, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if len(missing_before) == 1:
            one_gap_before[variant_id] = next(iter(missing_before))
        if IDENTITY in ids:
            assert admission[variant_id]['scope_accepted'] and not admission[variant_id]['play_accepted']
            affected[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if variant_id in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'remaining_missing_definitions': sorted(pool['matrix'][card]['name'] for card in missing_after),
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    completed, = (variant for variant, row in affected.items() if not row['remaining_missing_definitions'])
    assert one_gap_before == {completed: IDENTITY}
    assert gaps[1][1] == 0
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, A01, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'a01_generated_block_sha256': hash_bytes(dependencies_block((ROOT / A01).read_text()).encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'one_missing_definition_variants_before_after': [counts[1] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants': affected,
        'newly_definition_complete_variant': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        stream.write(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
