"""Check the selected identity and main/sideboard definition delta from ca0db981."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'ca0db981db2dda6f28767c54caf0064639836c3d'
NAME = 'Pithing Needle'
ORACLE_ID = 'a188fe7e-68de-4c7c-806c-bfe8fc7b44bf'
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
    assert new_names == old_names | {NAME} and NAME not in old_names

    pool, admission = read(POOL), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    identity = pool['matrix'][ORACLE_ID]
    assert identity == read(BACKLOG)['identities'][ORACLE_ID]['frozen_matrix']
    assert identity['oracle_object_hash'] == '15807f6998f39322474e944ef28088f2c167da02e691d277b40bd19bcf18a0a2'
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path']) if card.get('oracle_id') == ORACLE_ID)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']

    after = {row['oracle_id'] for row in live['cards'] if row['definition_registered']} & selected
    assert ORACLE_ID in after
    before = after - {ORACLE_ID}
    gaps = [Counter(), Counter()]
    changes, affected_by_zone = Counter(), Counter()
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
        affected_by_zone.update({zone: int(count > 0) for zone, count in copies.items()})
        if not current:
            scope = admission[key]
            assert initial == {ORACLE_ID} and scope['scope_accepted'] and not scope['play_accepted']
            sole[key] = {
                'copies': copies,
                'missing_at_base': sorted(initial),
                'missing_after_registration': sorted(current),
                **{field: scope[field] for field in ('scope_accepted', 'play_accepted', 'play_errors')},
            }
    assert (len(selected), len(pool['variants']), len(sole)) == (745, 1595, 5)
    assert [len(before), len(after)] == [98, 99] and [count[0] for count in gaps] == [97, 102]
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': ORACLE_ID,
        'oracle_object_hash': identity['oracle_object_hash'],
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{key: p[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in [*frozen, REGISTRY]},
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [count[0] for count in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants_by_zone': affected_by_zone,
        'affected_variant_gap_changes': changes,
        'sole_gap_variants': sole,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
