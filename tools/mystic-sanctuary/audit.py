"""Bind Mystic Sanctuary to its frozen Oracle row and measure definition gaps."""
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

BASE = '1de1d411d01eb6b49b63ff36dcbda0aeea86f761'
NAME = 'Mystic Sanctuary'
IDENTITY = '17b60106-a4c7-410a-8ac3-ec8e74e29a7c'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
REGISTRY = 'crates/mtg-cards/src/graveyard_lands_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
RULE_NUMBERS = ('305.6', '305.7', '400.7', '603.3d', '603.6a', '608.2b', '608.2d', '614.1d', '614.12', '616.1')


def at_base(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def audit():
    live = build()
    frozen = {POOL, ADMISSION, BACKLOG, RULES, PINS, *live['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(frozen)], cwd=ROOT, check=True)
    before_names = registrations(at_base(REGISTRY))
    assert NAME not in before_names
    assert registrations((ROOT / REGISTRY).read_text()) == before_names | {NAME}
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(at_base(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    selected = set(pool['selected_card_ids'])
    assert IDENTITY in selected and identity['deck_selected']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path'])
                  if c.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + c['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face

    definitions = {r['name']: r['oracle_id'] for r in live['cards'] if r['definition_registered']}
    assert definitions[NAME] == IDENTITY
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    usage = {zone: Counter() for zone in ('main', 'sideboard')}
    affected, completed = [], {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY not in ids:
            continue
        affected.append(key)
        copies = {zone: variant[zone].get(IDENTITY, 0) for zone in usage}
        for zone, count in copies.items():
            usage[zone][count] += 1
        assert not admission[key]['play_accepted']
        if not missing_after:
            assert missing_before == {IDENTITY}
            completed[key] = {
                'archetypes': sorted(name for name, row in backlog['decks'].items() if key in row['variants']),
                'copies': copies,
                'play_accepted': admission[key]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(frozen | {REGISTRY})},
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variant_count': len(affected),
        'affected_variant_copy_counts': usage,
        'completed_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
