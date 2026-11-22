"""Bind the implementation to the frozen Oracle object and measure its roster delta."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'cb4bf8ec6680550746588f4712d1b96b20e5c98c'
NAME = 'Engineered Explosives'
IDENTITY = '95fd897e-9086-42c4-8e0d-61bb02333c5f'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/engineered_explosives_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('107.3b', '113.7a', '121.1', '122.2', '202.3e', '400.7', '400.7d',
                '601.2b', '601.2f', '601.2g', '601.2h', '602.2b', '608.2h',
                '614.12', '701.8a', '701.17a', '702.44a', '702.44b')


def audit():
    live = build()
    assert REGISTRY in live['inputs']
    assert registrations((ROOT / REGISTRY).read_text()) == {NAME}
    for path in live['inputs']:
        if path.endswith('.rs') and path != REGISTRY:
            prior = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            assert registrations((ROOT / path).read_text()) == registrations(prior), path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage',
         ':(exclude)docs/coverage/c03/engineered-explosives/**'], cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert identity == row['frozen_matrix']
    assert identity['deck_selected'] and not identity['deck_limit_exception']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and not row['semantic_references']
    assert [ability['oracle_text'] for ability in identity['ability_review']] == face['oracle_text'].splitlines()
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert registered[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}
    gaps_before = Counter()
    gaps_after = Counter()
    usage = set()
    copies_by_zone = Counter()
    closed = {}
    for variant_id, variant in pool['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        missing = cards - before
        gaps_before[len(missing)] += 1
        gaps_after[len(cards - after)] += 1
        if IDENTITY not in cards:
            continue
        usage.add(variant_id)
        copies_by_zone.update({zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')})
        if missing == {IDENTITY}:
            assert admission[variant_id]['scope_accepted'] and not admission[variant_id]['play_accepted']
            closed[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items()
                                     if variant_id in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_definitions': {'base': [NAME], 'with_explosives': []},
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert usage == set(identity['source_list_usage'])
    assert len(closed) == 1
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, A01, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{key: ability[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for ability in identity['ability_review']],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'selected_identities': len(selected),
        'selected_definitions': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'stages': ['base', 'with_explosives'],
        'definition_complete_variants': [gaps_before[0], gaps_after[0]],
        'variant_counts_by_missing_identities': [gaps_before, gaps_after],
        'affected_variants': len(usage),
        'copies_in_frozen_variants': copies_by_zone,
        'variants_completed_by_this_registration': closed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    with parser.parse_args().output.open('x') as stream:
        stream.write(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
