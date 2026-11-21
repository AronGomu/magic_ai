"""Bind both printed faces and count the selected registry gaps from 15ebcc04."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = '15ebcc048e3899a2693d4e7da4ded3fc9f3a4e20'
FRONT, BACK = 'Sink into Stupor', 'Soporific Springs'
IDENTITY = 'bcc6eece-75ea-494c-b33a-d4477d504e0b'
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
    previous_names = registrations(previous)
    assert registrations((ROOT / REGISTRY).read_text()) == previous_names | {FRONT, BACK}
    assert {FRONT, BACK}.isdisjoint(previous_names)

    pool, admission = read(POOL), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    identity = pool['matrix'][IDENTITY]
    assert identity == read(BACKLOG)['identities'][IDENTITY]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path']) if c.get('oracle_id') == IDENTITY)
    assert oracle['layout'] == 'modal_dfc'
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    columns = ('name', 'colors', 'mana_cost', 'oracle_text', 'type_line')
    assert [{k: face[k] for k in columns} for face in oracle['card_faces']] == identity['faces']

    after = {row['oracle_id'] for row in live['cards'] if row['definition_registered']} & selected
    defined = {row['name']: row for row in live['cards'] if row['definition_registered']}
    assert defined[FRONT]['oracle_id'] == IDENTITY and not defined[BACK]['candidate_membership']
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    changes, affected_by_zone = Counter(), Counter()
    sole = {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY not in ids:
            continue
        changes[f'{len(missing_before)} to {len(missing_after)}'] += 1
        copies = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        affected_by_zone.update({zone: int(count > 0) for zone, count in copies.items()})
        if not missing_after:
            assert missing_before == {IDENTITY}
            assert admission[key]['scope_accepted'] and not admission[key]['play_accepted']
            sole[key] = {'copies': copies, 'frozen_admission': admission[key]['play_accepted']}
    assert (len(selected), len(pool['variants']), len(sole)) == (745, 1595, 6)
    assert [len(before), len(after)] == [99, 100] and [count[0] for count in gaps] == [102, 108]
    return {
        'base_commit': BASE,
        'name': identity['name'],
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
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
