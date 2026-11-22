"""Bind Moonshadow to the frozen C03 identity and measure its A01 registry reach."""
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

BASE = '7616e125bfe6d4c2f6a6d1d02c0f027f9338dc17'
NAME = 'Moonshadow'
IDENTITY = 'a3635b3f-839c-4fe5-83a5-7c70e8630184'
REGISTRY = 'crates/mtg-cards/src/combat_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('110.4a', '113.7a', '122.1a', '122.2', '122.3', '300.2', '400.3', '400.7',
                '601.2', '603.2c', '603.3a', '603.3b', '603.4', '603.6c', '603.10',
                '613.4c', '614.1c', '614.12', '616.1c', '700.1', '702.111a', '702.111b',
                '704.3', '704.5f', '704.5q', '704.8', '707.2')


def audit():
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            before = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            added = {NAME} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(before) | added, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets/parallel-implementation/selected',
         'docs/coverage', 'docs/r01', ':(exclude)docs/coverage/c03/moonshadow/**'],
        cwd=ROOT, check=True,
    )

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
    assert {key: oracle[key] for key in face} == face
    clauses = identity['ability_review']
    assert [clause['oracle_text'] for clause in clauses] == face['oracle_text'].splitlines()
    assert set(identity['keyword_rule_bindings']) == {'Menace'} and not row['semantic_references']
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
        members = set(variant['main']) | set(variant['sideboard'])
        prior, current = members - before, members - after
        gaps[0][len(prior)] += 1
        gaps[1][len(current)] += 1
        if IDENTITY in members:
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
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'paragraph_id', 'oracle_text')} for clause in clauses],
        'keyword_rule_bindings': identity['keyword_rule_bindings'],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'stages': ['base', 'with_moonshadow'],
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
    report = audit()
    with parser.parse_args().output.open('x') as stream:
        stream.write(json.dumps(report, ensure_ascii=False, indent=2, sort_keys=True) + '\n')
