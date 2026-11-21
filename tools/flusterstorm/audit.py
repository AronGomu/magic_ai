"""Verify the frozen Flusterstorm identity and its effect on A01 registry gaps."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from audit_coverage_reconcile import ROOT, build, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes
from generate_c03_backlog import START, END

BASE = '189766bb4f882ecc91c1328a4afffb2e9b0e25c0'
NAME = 'Flusterstorm'
IDENTITY = '86bf58f2-7f25-4e10-b797-25e0e8e67769'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'


def baseline(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT)


def dependency_block(payload):
    return START + payload.decode().split(START, 1)[1].split(END, 1)[0] + END


def read(path):
    return json.loads((ROOT / path).read_bytes())


def audit():
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            added = {NAME} if path == REGISTRY else set()
            before = registrations(baseline(path).decode())
            assert not (before & added)
            assert registrations((ROOT / path).read_text()) == before | added
    frozen = [POOL, ADMISSION, BACKLOG, RULES, *[p for p in live['inputs'] if not p.endswith('.rs')]]
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *frozen], cwd=ROOT, check=True)
    block = dependency_block((ROOT / A01).read_bytes())
    assert block == dependency_block(baseline(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path']) if card.get('oracle_id') == IDENTITY)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    for key, value in identity['faces'][0].items():
        assert oracle[key] == value

    registered = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY
    after = set(registered.values()) & set(pool['selected_card_ids'])
    before = after - {IDENTITY}
    gaps_before, gaps_after = Counter(), Counter()
    affected, completed = set(), {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps_before[len(missing_before)] += 1
        gaps_after[len(missing_after)] += 1
        if IDENTITY in ids:
            affected.add(key)
            assert admission[key]['scope_accepted'] and not admission[key]['play_accepted']
            if not missing_after:
                completed[key] = {
                    'archetypes': sorted(archetype for archetype, deck in backlog['decks'].items() if key in deck['variants']),
                    'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                    'missing_before': sorted(missing_before),
                    'missing_after': sorted(missing_after),
                }
    assert sorted(affected) == identity['source_list_usage']
    assert len(completed) == gaps_after[0] - gaps_before[0] == 2
    return {
        'base_commit': BASE,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{key: p[key] for key in ('face', 'paragraph_id', 'oracle_text')} for p in identity['ability_review']],
        'rules_sha256': pool['rules_source_hash'],
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'registry_sha256': sha(ROOT / REGISTRY),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [gaps_before[0], gaps_after[0]],
        'variants_using_flusterstorm': len(affected),
        'newly_definition_complete_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
