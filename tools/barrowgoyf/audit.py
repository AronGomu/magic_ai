"""Verify the frozen Barrowgoyf identity and measure the joint A01 definition gap."""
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

BASE = 'ce7ebc5cf60a9ad101919cf9a00b16498bf5c7a0'
NAME = 'Barrowgoyf'
IDENTITY = '74c0164c-130f-4572-9066-626c77f6e2ff'
SHERIFF = '2038138e-2e52-41e4-90fc-443fa054c5c0'
REGISTRY = 'crates/mtg-cards/src/combat_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
OTHER_TICKET = f'tickets/parallel-implementation/selected/card-{SHERIFF}.md'
RULE_NUMBERS = (
    '113.7a', '115.1d', '118.3', '118.11', '118.12', '120.3a', '120.3f',
    '120.8', '205.2a', '300.2', '302.6', '400.7', '400.7j', '510.2',
    '601.2', '603.2g', '603.3a', '603.3b', '603.5', '604.3', '608.2d',
    '613.4a', '701.17a', '701.17b', '701.17c', '701.17d', '702.2a', '702.2b',
    '702.2c', '702.2d', '702.2e', '702.2f', '702.15a', '702.15b', '702.15c',
    '702.15d', '702.15e', '702.15f', '704.5g', '704.5h', '707.2',
)


def audit(catalogue):
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            before = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            added = {NAME} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(before) | added, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets/parallel-implementation/selected',
         'docs/baselines', 'docs/coverage', 'docs/r01', ':(exclude)docs/coverage/c03/barrowgoyf/**'],
        cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert identity == owner['frozen_matrix'] and identity['deck_selected']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    clauses = identity['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert [clause['oracle_text'] for clause in clauses] == face['oracle_text'].splitlines()
    assert set(identity['keyword_rule_bindings']) == {'Deathtouch', 'Lifelink', 'Mill'}
    assert not identity['deck_limit_exception'] and not owner['semantic_references']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled and 'Shoot the Sheriff' not in compiled
    scanned = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert scanned[NAME] == IDENTITY and 'Shoot the Sheriff' not in scanned
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    with_barrowgoyf = {
        oid for oid in selected
        if {pool['matrix'][oid]['name'], pool['matrix'][oid]['faces'][0]['name']} & names
    }
    assert IDENTITY in with_barrowgoyf and SHERIFF in selected - with_barrowgoyf
    base = with_barrowgoyf - {IDENTITY}
    stages = {
        'base': base,
        'with_barrowgoyf': with_barrowgoyf,
        'with_sheriff_only_hypothetical': base | {SHERIFF},
        'with_both_hypothetical': with_barrowgoyf | {SHERIFF},
    }
    gaps = {name: Counter() for name in stages}
    usage, joint = {}, {}
    for key, variant in pool['variants'].items():
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {name: members - present for name, present in stages.items()}
        assert variant == backlog['variants'][key]
        for name, omitted in missing.items():
            gaps[name][len(omitted)] += 1
        if IDENTITY in members:
            usage[key] = {
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_definition_counts': {name: len(omitted) for name, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
        if missing['base'] == {IDENTITY, SHERIFF}:
            joint[key] = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'copy_counts': {
                    oid: {zone: variant[zone].get(oid, 0) for zone in ('main', 'sideboard')}
                    for oid in (IDENTITY, SHERIFF)
                },
                'missing_definitions': {name: sorted(omitted) for name, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(identity['source_list_usage'])
    assert len(joint) == 1 and all(not row['play_accepted'] for row in usage.values())
    assert gaps['base'][0] == gaps['with_barrowgoyf'][0] == gaps['with_sheriff_only_hypothetical'][0]
    assert gaps['with_both_hypothetical'][0] == gaps['base'][0] + 1
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, OTHER_TICKET,
                                   binding['path'], 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'keyword_rule_bindings': identity['keyword_rule_bindings'],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'definition_basis': 'Compiled turn catalogue matched to the canonical or front-face frozen name',
        'compiled_turn_definitions': [len(compiled) - 1, len(compiled)],
        'compiled_names_missing_from_source_scanner': sorted(names - scanned.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {name: len(present) for name, present in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {name: counts[0] for name, counts in gaps.items()},
        'variant_counts_by_missing_identities': gaps,
        'copies_by_zone': {zone: sum(row['copies'][zone] for row in usage.values())
                           for zone in ('main', 'sideboard')},
        'affected_variants': usage,
        'joint_variant_gap': joint,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        json.dump(audit(args.catalogue), stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write('\n')
