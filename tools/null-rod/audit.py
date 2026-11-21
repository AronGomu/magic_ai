"""Reproduce Null Rod's selected definition and variant delta against 159fcc54."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = '159fcc54c950d27f7fb7fc56284d922fc2022b38'
NAME = 'Null Rod'
ORACLE_ID = '2f83ca86-e23d-40f7-8085-6928d8cfef9b'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'


def audit():
    live = build()
    frozen = [POOL, ADMISSION, BACKLOG, RULES]
    unchanged = sorted(set(frozen) | (set(live['inputs']) - {REGISTRY}))
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *unchanged], cwd=ROOT, check=True)
    previous = subprocess.check_output(['git', 'show', f'{BASE}:{REGISTRY}'], cwd=ROOT, text=True)
    old_names = registrations(previous)
    new_names = registrations((ROOT / REGISTRY).read_text())
    assert new_names - old_names == {NAME} and old_names < new_names

    pool, admission = read(POOL), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    identity = pool['matrix'][ORACLE_ID]
    assert identity == read(BACKLOG)['identities'][ORACLE_ID]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path']) if c.get('oracle_id') == ORACLE_ID)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']

    registered = {row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert ORACLE_ID in registered
    after = registered & selected
    before = after - {ORACLE_ID}
    gaps = [Counter(), Counter()]
    changes, copies_by_zone = Counter(), Counter()
    sole = {}
    for key, variant in pool['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        initial, current = cards - before, cards - after
        gaps[0][len(initial)] += 1
        gaps[1][len(current)] += 1
        if ORACLE_ID not in cards:
            continue
        changes[f'{len(initial)} to {len(current)}'] += 1
        copies = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
        for zone, count in copies.items():
            copies_by_zone[zone] += bool(count)
        if not current:
            scope = admission[key]
            assert initial == {ORACLE_ID} and scope['scope_accepted'] and not scope['play_accepted']
            assert copies == {'main': 0, 'sideboard': 1}
            sole[key] = {
                'copies': copies,
                'missing_at_base': sorted(initial),
                'missing_after_registration': sorted(current),
                **{field: scope[field] for field in ('scope_accepted', 'play_accepted', 'play_errors')},
            }
    assert (len(selected), len(pool['variants']), len(sole)) == (745, 1595, 9)
    assert [len(before), len(after)] == [96, 97] and [d[0] for d in gaps] == [81, 90]
    return {
        'scope': 'Oracle identity definition presence in both main decks and sideboards',
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': ORACLE_ID,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in [*frozen, REGISTRY]},
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [d[0] for d in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants_by_zone': copies_by_zone,
        'affected_variant_gap_changes': changes,
        'sole_gap_variants': sole,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
