"""Bind Spell Pierce to the frozen Oracle identity and measure roster coverage."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from counterbalance.audit import dependencies_block
from freeze_selected_pool import sha as hash_bytes

BASE = '871d34d1829afb2e2cbd14c871853f0c1e321f58'
NAME = 'Spell Pierce'
IDENTITY = 'd64b0848-0193-4025-ba62-63ecd8fb9f50'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'


def at_base(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def audit():
    report = build()
    frozen = {POOL, ADMISSION, BACKLOG, RULES, *report['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(frozen)], cwd=ROOT, check=True)
    previous_registry = registrations(at_base(REGISTRY))
    assert NAME not in previous_registry
    assert registrations((ROOT / REGISTRY).read_text()) == previous_registry | {NAME}
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(at_base(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path']) if c.get('oracle_id') == IDENTITY)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    faces = identity['faces']
    assert len(faces) == 1
    for key in ('name', 'mana_cost', 'colors', 'color_identity', 'type_line', 'oracle_text', 'layout', 'cmc', 'keywords'):
        assert oracle[key] == faces[0][key]

    definitions = {row['name']: row['oracle_id'] for row in report['cards'] if row['definition_registered']}
    assert definitions[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    usage = [Counter(), Counter()]
    affected, completed = [], {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY not in ids:
            continue
        affected.append(key)
        copies = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        usage[0][copies['main']] += 1
        usage[1][copies['sideboard']] += 1
        assert not admission[key]['play_accepted']
        if not missing_after:
            assert missing_before == {IDENTITY}
            completed[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': copies,
                'missing_before': sorted(missing_before),
                'missing_after': [],
                'play_accepted': admission[key]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    return {
        'base_commit': BASE,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'faces': faces,
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')} for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(frozen | {REGISTRY})},
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variant_count': len(affected),
        'affected_variant_copy_counts': dict(zip(('main', 'sideboard'), usage)),
        'completed_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
