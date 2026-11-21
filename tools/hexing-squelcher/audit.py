"""Bind Hexing Squelcher to the frozen Oracle row and measure its A01 impact."""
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

BASE = 'b8089c8ff394b6e2e4a3d43a5cf3c9c5d6ccf879'
NAME = "Hexing Squelcher"
IDENTITY = '96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
RULE_NUMBERS = ('101.2', '113.6g', '113.7a', '115.1a', '117.3b', '118.12a',
                '119.4', '202.3', '302.1', '400.7', '601.2c', '601.2f',
                '601.2g', '601.2h', '601.2i', '603.2e', '603.3a', '603.3b',
                '604.2', '611.3a', '611.3b', '613.1b', '613.1d', '613.1f',
                '613.7a', '613.8a', '613.8b', '613.11', '701.6a', '702.21a',
                '704.5a', '707.2')

def at_base(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def audit():
    live = build()
    unchanged = {POOL, ADMISSION, BACKLOG, RULES, PINS, TICKET, *live['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(unchanged)], cwd=ROOT, check=True)
    before_names = registrations(at_base(REGISTRY))
    assert NAME not in before_names
    assert registrations((ROOT / REGISTRY).read_text()) == before_names | {NAME}
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(at_base(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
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

    definitions = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert definitions[NAME] == IDENTITY
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    missing = [Counter(), Counter()]
    usage = {zone: Counter() for zone in ('main', 'sideboard')}
    affected, closest = [], {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        before_gap, after_gap = ids - before, ids - after
        missing[0][len(before_gap)] += 1
        missing[1][len(after_gap)] += 1
        if IDENTITY not in ids:
            continue
        assert not admission[key]['play_accepted']
        affected.append(key)
        copies = {zone: variant[zone].get(IDENTITY, 0) for zone in usage}
        for zone, count in copies.items():
            usage[zone][count] += 1
        closest[key] = {
            'archetypes': sorted(name for name, row in backlog['decks'].items() if key in row['variants']),
            'copies': copies,
            'missing': [{'oracle_id': card, 'name': pool['matrix'][card]['name']} for card in sorted(after_gap)],
            'play_accepted': admission[key]['play_accepted'],
        }
    assert sorted(affected) == identity['source_list_usage']
    minimum = min(len(row['missing']) for row in closest.values())
    closest = {key: row for key, row in closest.items() if len(row['missing']) == minimum}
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
        'closest_affected_variants': closest,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
