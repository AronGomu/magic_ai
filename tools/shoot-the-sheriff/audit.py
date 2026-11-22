"""Verify Shoot the Sheriff's frozen identity and measure A01 definition coverage."""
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
NAME = 'Shoot the Sheriff'
IDENTITY = '2038138e-2e52-41e4-90fc-443fa054c5c0'
BARROWGOYF = '74c0164c-130f-4572-9066-626c77f6e2ff'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
COMPANION_TICKET = f'tickets/parallel-implementation/selected/card-{BARROWGOYF}.md'
RULE_NUMBERS = ('110.4a', '115.1a', '205.3m', '304.1', '400.7', '601.2c', '601.2f',
                '601.2g', '601.2h', '608.2b', '608.2n', '613.1d', '614.6',
                '700.12', '701.8a', '701.8c', '702.11b', '702.12b', '702.16b',
                '702.18a', '702.21a', '702.73a')


def audit(catalogue):
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            old = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            added = {NAME} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(old) | added, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets/parallel-implementation/selected',
         'docs/coverage', 'docs/baselines', 'docs/r01',
         ':(exclude)docs/coverage/c03/shoot-the-sheriff/**'],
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
    clause, = identity['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert clause['oracle_text'] == face['oracle_text'] and clause['face'] == 0
    assert not identity['keyword_rule_bindings'] and not owner['semantic_references']
    assert not identity['deck_limit_exception']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    source_names = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert source_names[NAME] == IDENTITY
    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled
    names = set(compiled)
    selected = set(pool['selected_card_ids'])
    with_sheriff = {
        oid for oid in selected
        if {pool['matrix'][oid]['name'], pool['matrix'][oid]['faces'][0]['name']} & names
    }
    assert IDENTITY in with_sheriff and BARROWGOYF not in with_sheriff
    base = with_sheriff - {IDENTITY}
    stages = {
        'base': base,
        'with_shoot_the_sheriff': with_sheriff,
        'with_barrowgoyf': base | {BARROWGOYF},
        'with_both': with_sheriff | {BARROWGOYF},
    }
    gaps = {name: Counter() for name in stages}
    sheriff_usage = {}
    newly_complete = {name: [] for name in stages if name != 'base'}
    for key, variant in sorted(pool['variants'].items()):
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {name: sorted(members - definitions) for name, definitions in stages.items()}
        for name, absent in missing.items():
            gaps[name][len(absent)] += 1
            if name != 'base' and missing['base'] and not absent:
                newly_complete[name].append(key)
        if IDENTITY not in members:
            continue
        assert admission[key]['resolved'] == variant and admission[key]['scope_accepted']
        assert not admission[key]['play_accepted']
        sheriff_usage[key] = {
            'deck_sizes': {zone: sum(variant[zone].values()) for zone in ('main', 'sideboard')},
            'sheriff_copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
            'barrowgoyf_copies': {zone: variant[zone].get(BARROWGOYF, 0) for zone in ('main', 'sideboard')},
            'missing': {name: [{'oracle_id': oid, 'name': pool['matrix'][oid]['name']}
                               for oid in absent] for name, absent in missing.items()},
            'play_accepted': admission[key]['play_accepted'],
            'play_errors': admission[key]['play_errors'],
        }
    assert set(sheriff_usage) == set(identity['source_list_usage'])
    completes_with_pair = [key for key, row in sheriff_usage.items()
                           if row['missing']['with_shoot_the_sheriff'] and not row['missing']['with_both']]
    complete, = completes_with_pair
    assert sheriff_usage[complete]['deck_sizes'] == {'main': 60, 'sideboard': 15}
    assert sheriff_usage[complete]['sheriff_copies'] == {'main': 0, 'sideboard': 1}
    assert {row['oracle_id'] for row in sheriff_usage[complete]['missing']['base']} == {IDENTITY, BARROWGOYF}

    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET,
                                   COMPANION_TICKET, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': NAME,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'paragraph_id', 'oracle_text')},
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': {'base': len(compiled) - 1, 'with_shoot_the_sheriff': len(compiled)},
        'compiled_names_missing_from_source_scanner': sorted(names - source_names.keys()),
        'source_scanner_names_missing_from_compiled': sorted(source_names.keys() - names),
        'definition_basis': 'Compiled turn catalogue matched to frozen canonical and front-face names',
        'barrowgoyf_basis': 'Hypothetical definition membership pending companion integration',
        'selected_identities': len(selected),
        'selected_definitions': {name: len(definitions) for name, definitions in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {name: counts[0] for name, counts in gaps.items()},
        'variant_counts_by_missing_identities': gaps,
        'newly_definition_complete_variants': newly_complete,
        'sheriff_variants': sheriff_usage,
        'variant_completed_with_pair': complete,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        stream.write(json.dumps(audit(args.catalogue), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
