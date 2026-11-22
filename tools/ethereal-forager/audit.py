"""Verify Ethereal Forager's frozen Oracle identity and definition coverage in A01."""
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

BASE = 'a4b49809fc06c373099652a8944090b93c97593f'
NAME = 'Ethereal Forager'
IDENTITY = 'a3f3a5b5-b931-4961-828c-501a33e5a0a0'
STEAM = '17039058-822d-409f-938c-b727a366ba63'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/ethereal_forager_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('113.7a', '400.7', '400.7d', '400.8', '406.6', '508.1m', '601.2f', '601.2g',
                '601.2h', '603.3a', '607.2q', '607.5', '608.2d', '702.9a', '702.9b',
                '702.66a', '702.66b')


def audit():
    live = build()
    assert registrations((ROOT / REGISTRY).read_text()) == {NAME}
    assert REGISTRY in live['inputs']
    for path in live['inputs']:
        if path.endswith('.rs') and path != REGISTRY:
            base = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            assert registrations((ROOT / path).read_text()) == registrations(base), path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage',
         ':(exclude)docs/coverage/c03/ethereal-forager/**'], cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    assert identity['deck_selected'] and not identity['deck_limit_exception']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + row['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and not backlog['identities'][IDENTITY]['semantic_references']
    assert [row['oracle_text'] for row in identity['ability_review']] == face['oracle_text'].splitlines()
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY and STEAM not in registered.values()
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}

    # The paired count models Steam Vents independently. Its registration and
    # play admission are outside this implementation.
    gap_counts = [Counter(), Counter(), Counter()]
    affected = {}
    paired_variants = []
    for variant_id, variant in pool['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        prior = cards - before
        gaps = [prior, cards - after, cards - (after | {STEAM})]
        for counts, missing in zip(gap_counts, gaps):
            counts[len(missing)] += 1
        if prior == {IDENTITY, STEAM}:
            paired_variants.append(variant_id)
        if IDENTITY in cards:
            assert admission[variant_id]['scope_accepted'] and not admission[variant_id]['play_accepted']
            affected[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if variant_id in deck['variants']),
                'copies': {zone: {pool['matrix'][card]['name']: variant[zone].get(card, 0)
                                  for card in (IDENTITY, STEAM)} for zone in ('main', 'sideboard')},
                'missing_definitions': {
                    stage: sorted(pool['matrix'][card]['name'] for card in missing)
                    for stage, missing in zip(('base', 'with_forager', 'with_both'), gaps)
                },
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert sorted(affected) == sorted(identity['source_list_usage'])
    assert len(paired_variants) == 1
    assert [counts[0] for counts in gap_counts] == [125, 125, 126]

    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, A01, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: row[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for row in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'a01_generated_block_sha256': hash_bytes(dependencies_block((ROOT / A01).read_text()).encode()),
        'selected_identities': len(selected),
        'selected_definitions': [len(before), len(after), len(after | {STEAM})],
        'frozen_variants': len(pool['variants']),
        'stages': ['base', 'with_forager', 'with_forager_and_steam_vents'],
        'definition_complete_variants': [counts[0] for counts in gap_counts],
        'variant_counts_by_missing_identities': gap_counts,
        'affected_variants': affected,
        'variant_closed_by_both_definitions': paired_variants[0],
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        stream.write(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
