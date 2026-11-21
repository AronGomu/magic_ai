"""Verify the frozen Damping Sphere identity and the A01 registry delta."""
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

BASE = '189766bb4f882ecc91c1328a4afffb2e9b0e25c0'
NAME = 'Damping Sphere'
IDENTITY = 'fd50d76c-7654-47b9-a5b6-d075874e4357'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'


def baseline(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def audit():
    live = build()
    unchanged = [POOL, ADMISSION, BACKLOG, RULES, *[p for p in live['inputs'] if p != REGISTRY]]
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *unchanged], cwd=ROOT, check=True)
    previous_registry = registrations(baseline(REGISTRY))
    assert NAME not in previous_registry
    assert registrations((ROOT / REGISTRY).read_text()) == previous_registry | {NAME}
    a01_block = dependencies_block((ROOT / A01).read_text())
    assert a01_block == dependencies_block(baseline(A01))

    pool = read(POOL)
    admission = read(ADMISSION)
    backlog = read(BACKLOG)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path']) if c.get('oracle_id') == IDENTITY)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    for key in ('name', 'mana_cost', 'colors', 'type_line', 'oracle_text', 'layout', 'cmc', 'keywords'):
        assert oracle[key] == identity['faces'][0][key]

    definitions = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert definitions[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    affected = set()
    completed = {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY in ids:
            affected.add(key)
            status = admission[key]
            assert status['scope_accepted'] and not status['play_accepted']
            if missing_after:
                continue
            assert missing_before == {IDENTITY}
            completed[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items()
                                     if key in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_before': sorted(missing_before),
                'missing_after': sorted(missing_after),
                'play_accepted': status['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    assert len(completed) == 2
    return {
        'base_commit': BASE,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(set(unchanged + [REGISTRY]))},
        'a01_generated_block_sha256': hash_bytes(a01_block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variant_count': len(affected),
        'completed_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
