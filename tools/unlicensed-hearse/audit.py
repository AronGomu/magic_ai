"""Bind the new controlled definition to frozen Oracle and A01 membership."""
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

BASE = '4d7c2437500baab772dabfeee62738ef95d892f0'
NAME = 'Unlicensed Hearse'
IDENTITY = 'c640654c-487e-4a2c-aced-126ed835b78f'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
REGISTRY = 'crates/mtg-cards/src/graveyard_lands_family.rs'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
RULE_NUMBERS = (
    '107.1b', '113.7a', '115.3', '115.7d', '117.1b', '118.3', '205.1b', '208.3',
    '301.7a', '301.7b', '302.6', '400.7', '514.2', '601.2c', '602.2b', '602.5a',
    '604.3', '607.2a', '607.5', '608.2b', '613.4a', '613.4b', '613.4c',
    '702.122a', '704.5f', '707.2', '707.10',
)


def audit():
    coverage = build()
    frozen = {POOL, ADMISSION, BACKLOG, RULES, PINS, TICKET, *coverage['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(frozen)], cwd=ROOT, check=True)

    def original(path):
        return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)

    before_registrations = registrations(original(REGISTRY))
    assert NAME not in before_registrations
    assert registrations((ROOT / REGISTRY).read_text()) == before_registrations | {NAME}
    a01 = dependencies_block((ROOT / A01).read_text())
    assert a01 == dependencies_block(original(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    card = backlog['identities'][IDENTITY]
    assert card['frozen_matrix'] == identity
    assert not card['semantic_references'] and identity['deck_selected']
    assert not identity['deck_limit_exception'] and sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + row['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert {row['oracle_text'] for row in identity['ability_review']} == set(face['oracle_text'].splitlines())
    paragraphs = {}
    rules = (ROOT / RULES).read_bytes()
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {row['name']: row['oracle_id'] for row in coverage['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    copies = {zone: Counter() for zone in ('main', 'sideboard')}
    affected = {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        remaining = ids - after
        gaps[0][len(ids - before)] += 1
        gaps[1][len(remaining)] += 1
        if IDENTITY in ids:
            assert not admission[key]['play_accepted']
            for zone, counts in copies.items():
                counts[variant[zone].get(IDENTITY, 0)] += 1
            affected[key] = {
                'missing': sorted(pool['matrix'][card]['name'] for card in remaining),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in copies},
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'play_accepted': admission[key]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    minimum = min(len(row['missing']) for row in affected.values())
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'definition_hash': identity['oracle_object_hash'],
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(frozen | {REGISTRY})},
        'a01_generated_block_sha256': hash_bytes(a01.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variant_count': len(affected),
        'affected_variant_copy_counts': copies,
        'smallest_remaining_gap_in_affected_variants': minimum,
        'closest_affected_variants': {key: row for key, row in affected.items() if len(row['missing']) == minimum},
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
