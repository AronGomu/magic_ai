"""Bind Counterbalance to the frozen Oracle row and count A01 definition gaps."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes
from generate_c03_backlog import START, END

BASE = '77eda227c3a919a48a27ba640f065898c4d14f50'
NAME = 'Counterbalance'
IDENTITY = '088dfd02-c0e0-41d1-9923-efe023fb2ad1'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'


def baseline(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def dependencies_block(text):
    return START + text.split(START, 1)[1].split(END, 1)[0] + END + '\n'


def audit():
    live = build()
    frozen = [POOL, ADMISSION, BACKLOG, RULES]
    for path in live['inputs']:
        if path.endswith('.rs'):
            # Declaration representation can change while preserving membership.
            expected = registrations(baseline(path))
            additions = {NAME} if path == REGISTRY else set()
            assert not expected & additions
            assert registrations((ROOT / path).read_text()) == expected | additions
        else:
            frozen.append(path)
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *frozen], cwd=ROOT, check=True)
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(baseline(A01))

    pool, admission = read(POOL), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    identity = pool['matrix'][IDENTITY]
    backlog = read(BACKLOG)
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
    after = set(definitions.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    variant_rows = {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY in ids:
            a = admission[key]
            assert a['scope_accepted'] and not a['play_accepted']
            variant_rows[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items()
                                     if key in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_before': sorted(missing_before),
                'missing_after': sorted(missing_after),
                'play_accepted': a['play_accepted'],
            }
    assert sorted(variant_rows) == identity['source_list_usage']
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(set(frozen + [REGISTRY]))},
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants': variant_rows,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
