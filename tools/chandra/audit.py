"""Audit Chandra's pinned Oracle text and its effect on frozen roster completeness."""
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

BASE = '0bef771c8f3950a8b23aa634e3c86a8f4d088478'
NAME = 'Chandra, Chill of Compliance'
IDENTITY = 'c3dfa1e2-6785-49a0-a194-fb842a8eb63c'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/chandra_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = (
    '106.4', '106.6', '107.3a', '114.2', '114.5', '122.1d', '306.5b',
    '400.7j', '502.3', '601.2h', '601.2i', '603.3a', '605.1a',
    '606.3', '606.4', '606.6', '608.2b', '608.2c', '701.25a', '704.5i', '707.10', '707.10c',
)


def audit():
    live = build()
    frozen = {POOL, ADMISSION, BACKLOG, RULES, 'data/reference-engines.json', TICKET}
    for path in live['inputs']:
        if path == REGISTRY:
            assert registrations((ROOT / path).read_text()) == {NAME}
        elif path.endswith('.rs'):
            original = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            assert registrations((ROOT / path).read_text()) == registrations(original)
        else:
            frozen.add(path)
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage',
         ':(exclude)docs/coverage/c03/chandra/**'], cwd=ROOT, check=True,
    )
    a01_block = dependencies_block((ROOT / A01).read_text())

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
    assert {para['oracle_text'] for para in identity['ability_review']} == set(face['oracle_text'].splitlines())
    emblem, = (part for part in oracle['all_parts'] if part['name'] == NAME + ' Emblem')
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY and emblem['name'] not in registered
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    affected = {}
    for variant_id, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY in ids:
            assert admission[variant_id]['scope_accepted'] and not admission[variant_id]['play_accepted']
            affected[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if variant_id in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'remaining_missing_definitions': sorted(pool['matrix'][card]['name'] for card in missing_after),
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    completed = sorted(variant for variant, row in affected.items() if not row['remaining_missing_definitions'])
    assert len(completed) == 1
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'emblem_reference': emblem,
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(frozen | set(live['inputs']) | {A01})},
        'a01_generated_block_sha256': hash_bytes(a01_block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants': affected,
        'newly_definition_complete_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
