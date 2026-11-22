"""Verify the frozen Nethergoyf clauses and measure the joint A01 definition gap."""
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

BASE = 'c93762ece372e5b2806e0ad2c490ae7ea256d3c4'
NAME = 'Nethergoyf'
IDENTITY = '040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9'
KAITO = 'fa43077b-5d8b-4fb1-8dda-2a9185e6715e'
REGISTRY = 'crates/mtg-cards/src/combat_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKETS = [f'tickets/parallel-implementation/selected/card-{oid}.md' for oid in (IDENTITY, KAITO)]
RULE_NUMBERS = (
    '109.5', '113.6a', '115.1a', '118.9c', '202.3', '205.2a', '205.2b',
    '205.2c', '302.1', '400.7', '601.2a', '601.2b', '601.2f', '601.2g',
    '601.2h', '601.2i', '604.3', '611.3a', '613.1d', '613.1g',
    '702.138a', '702.138b', '702.138c', '702.138d',
)


def audit(catalogue):
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            prior = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            additions = {NAME} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(prior) | additions, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets/parallel-implementation/selected',
         'docs/baselines', 'docs/coverage', 'docs/r01', ':(exclude)docs/coverage/c03/nethergoyf/**'],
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
    assert Counter(clause['oracle_text'] for clause in clauses) == Counter(face['oracle_text'].splitlines())
    assert set(identity['keyword_rule_bindings']) == {'Escape'}
    assert not identity['deck_limit_exception'] and not owner['semantic_references']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled
    unimplemented = pool['matrix'][KAITO]['name']
    assert unimplemented not in compiled
    scanned = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert scanned[NAME] == IDENTITY and unimplemented not in scanned
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    present = {
        oid for oid in selected
        if {pool['matrix'][oid]['name'], pool['matrix'][oid]['faces'][0]['name']} & names
    }
    assert IDENTITY in present and KAITO in selected - present
    base = present - {IDENTITY}
    stages = {
        'base': base,
        'with_nethergoyf': present,
        'with_kaito_only_hypothetical': base | {KAITO},
        'with_both_hypothetical': present | {KAITO},
    }
    gaps = {name: Counter() for name in stages}
    usage, joint = {}, {}
    for key, variant in pool['variants'].items():
        members = set(variant['main']) | set(variant['sideboard'])
        assert variant == backlog['variants'][key]
        missing = {name: members - registered for name, registered in stages.items()}
        for name, omitted in missing.items():
            gaps[name][len(omitted)] += 1
        if IDENTITY in members:
            usage[key] = {
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_definition_counts': {name: len(omitted) for name, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
        if missing['base'] == {IDENTITY, KAITO}:
            joint[key] = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'copy_counts': {
                    oid: {zone: variant[zone].get(oid, 0) for zone in ('main', 'sideboard')}
                    for oid in (IDENTITY, KAITO)
                },
                'missing_definitions': {name: sorted(omitted) for name, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(identity['source_list_usage'])
    assert len(joint) == 1 and all(not row['play_accepted'] for row in usage.values())
    assert gaps['base'][0] == gaps['with_nethergoyf'][0] == gaps['with_kaito_only_hypothetical'][0]
    assert gaps['with_both_hypothetical'][0] == gaps['base'][0] + 1
    inputs = set(live['inputs']) | {*TICKETS, POOL, ADMISSION, BACKLOG, RULES,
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
        'source_scanner_definitions': len(scanned),
        'compiled_names_missing_from_source_scanner': sorted(names - scanned.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {name: len(registered) for name, registered in stages.items()},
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
