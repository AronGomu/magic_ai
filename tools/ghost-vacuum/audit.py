"""Bind Ghost Vacuum to its frozen Oracle identity and count A01 definition gaps."""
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

BASE = 'ed53d20933e9b49588d6d5f6c11f5b45b11788ba'
NAME = 'Ghost Vacuum'
IDENTITY = '4ef583ab-e0a0-4e4b-bd65-af766038b1fd'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
REGISTRY = 'crates/mtg-cards/src/graveyard_lands_family.rs'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
RULE_NUMBERS = (
    '113.7a', '115.1c', '117.1b', '118.3', '122.1b', '122.2', '205.1b', '205.3d',
    '307.5', '400.7', '400.7j', '400.8', '601.2c', '601.2f', '601.2g', '601.2h',
    '602.2b', '602.5a', '602.5d', '603.6a', '603.6b', '607.2a', '607.5', '608.2b',
    '608.2c', '609.3', '611.2c', '611.2e', '613.1d', '613.1f', '613.4b', '613.4c',
    '613.7b', '613.7c', '614.12', '701.21a', '702.9b', '707.2', '707.10',
)


def audit():
    live = build()
    unchanged = {POOL, ADMISSION, BACKLOG, RULES, PINS, TICKET, *live['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(unchanged)], cwd=ROOT, check=True)

    def at_base(path):
        return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)

    previous = registrations(at_base(REGISTRY))
    assert NAME not in previous
    assert registrations((ROOT / REGISTRY).read_text()) == previous | {NAME}
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(at_base(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    assert not backlog['identities'][IDENTITY]['semantic_references']
    selected = set(pool['selected_card_ids'])
    assert identity['deck_selected'] and not identity['deck_limit_exception'] and IDENTITY in selected
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert {p['oracle_text'] for p in identity['ability_review']} == set(face['oracle_text'].splitlines())

    definitions = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert definitions[NAME] == IDENTITY
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    missing = [Counter(), Counter()]
    usage = {zone: Counter() for zone in ('main', 'sideboard')}
    affected = {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        before_gap, after_gap = ids - before, ids - after
        missing[0][len(before_gap)] += 1
        missing[1][len(after_gap)] += 1
        if IDENTITY not in ids:
            continue
        assert not admission[key]['play_accepted']
        copies = {zone: variant[zone].get(IDENTITY, 0) for zone in usage}
        for zone, count in copies.items():
            usage[zone][count] += 1
        affected[key] = {
            'archetypes': sorted(name for name, row in backlog['decks'].items() if key in row['variants']),
            'copies': copies,
            'missing': [{'oracle_id': card, 'name': pool['matrix'][card]['name']} for card in sorted(after_gap)],
            'play_accepted': admission[key]['play_accepted'],
        }
    assert sorted(affected) == identity['source_list_usage']
    minimum = min(len(row['missing']) for row in affected.values())
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(unchanged | {REGISTRY})},
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in missing],
        'variant_counts_by_missing_identities_before_after': missing,
        'affected_variant_count': len(affected),
        'affected_variant_copy_counts': usage,
        'smallest_remaining_gap_in_affected_variants': minimum,
        'closest_affected_variants': {key: row for key, row in affected.items() if len(row['missing']) == minimum},
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
