"""Bind Cursed Totem to the frozen definition and count the A01 registry delta."""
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

BASE = 'cd185eb28b0d1d1abccbd31ebf7272a230c9d66b'
NAME = 'Cursed Totem'
IDENTITY = '6225a704-430a-4f56-ad87-0e8d87f285f5'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('101.2', '109.2', '113.3b', '113.6', '113.7a', '301.2', '302.6',
                '400.7', '514.2', '601.2g', '602.2', '602.5', '605.3', '611.3b',
                '613.1d', '702.122a', '734.1')


def audit():
    live = build()
    for path in live['inputs']:
        if not path.endswith('.rs'):
            continue
        before = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
        added = {NAME} if path == REGISTRY else set()
        assert registrations((ROOT / path).read_text()) == registrations(before) | added, path

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert identity == row['frozen_matrix'] and identity['deck_selected']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    clause, = identity['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert clause['oracle_text'] == face['oracle_text']
    assert not oracle.get('all_parts') and not row['semantic_references']

    assert sha(ROOT / RULES) == pool['rules_source_hash']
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
    gaps = [Counter(), Counter()]
    usage = {}
    for key, variant in pool['variants'].items():
        names = set(variant['main']) | set(variant['sideboard'])
        prior, current = names - before, names - after
        gaps[0][len(prior)] += 1
        gaps[1][len(current)] += 1
        if IDENTITY in names:
            usage[key] = {
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_definitions': [len(prior), len(current)],
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(identity['source_list_usage'])
    assert all(not variant['play_accepted'] for variant in usage.values())
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'definition_sha256': identity['oracle_object_hash'],
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'paragraph_id', 'oracle_text')},
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'stages': ['base', 'with_cursed_totem'],
        'selected_identities': len(selected),
        'selected_definitions': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities': gaps,
        'affected_variants': usage,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = audit()
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True) + '\n')
