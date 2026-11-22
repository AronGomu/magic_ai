"""Bind the compiled Kaito catalogue and joint Nethergoyf gap to frozen A01 inputs."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'c93762ec'
KAITO = 'fa43077b-5d8b-4fb1-8dda-2a9185e6715e'
NETHERGOYF = '040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9'
EMBLEM = 'b1d3c5ee-22fe-46e6-86ec-185f296d13a7'
NAME = 'Kaito, Bane of Nightmares'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
RULE_NUMBERS = (
    '113.7a', '114.2', '114.4', '118.11', '119.3', '119.4', '122.1d', '205.1a', '306.5b',
    '400.7', '506.3a', '506.3b', '506.3c', '506.3d', '506.4c', '508.4', '508.4a', '508.4d',
    '509.1h', '510.4', '602.2b', '606.2', '606.3', '606.4', '608.2b', '613.1d', '613.1f',
    '613.4b', '613.4c', '613.6', '614.12', '701.25a', '702.11b', '702.49a', '702.49b',
    '702.49c', '702.49d', '704.5i', '707.10',
)


def audit(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][KAITO]
    owner = backlog['identities'][KAITO]
    assert identity == owner['frozen_matrix'] and identity['deck_selected']
    assert not identity['deck_limit_exception'] and not identity['whole_card_support_certified']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == KAITO and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert identity['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = identity['faces']
    clauses = identity['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert set(identity['keyword_rule_bindings']) == {'Ninjutsu', 'Surveil'}
    assert EMBLEM not in pool['selected_card_ids']
    assert any(obj['name'] == NAME + ' Emblem' and obj['component'] == 'combo_piece'
               for obj in oracle['all_parts'])
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled and 'Nethergoyf' not in compiled
    live = build()
    source_names = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert source_names[NAME] == KAITO and 'Nethergoyf' not in source_names
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    current = {
        identity for identity in selected
        if {pool['matrix'][identity]['name'], pool['matrix'][identity]['faces'][0]['name']} & names
    }
    base = current - {KAITO}
    stages = {
        'base': base,
        'kaito': current,
        'nethergoyf_only_projected': base | {NETHERGOYF},
        'both_projected': current | {NETHERGOYF},
    }
    gaps = {name: Counter() for name in stages}
    usage, joint = {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {stage: members - present for stage, present in stages.items()}
        for stage, omitted in missing.items():
            gaps[stage][len(omitted)] += 1
        if KAITO in members:
            usage[key] = {zone: variant[zone].get(KAITO, 0) for zone in ('main', 'sideboard')}
        if missing['base'] == {KAITO, NETHERGOYF}:
            joint[key] = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'copy_counts': {
                    identity: {zone: variant[zone].get(identity, 0) for zone in ('main', 'sideboard')}
                    for identity in (KAITO, NETHERGOYF)
                },
                'missing_definitions': {stage: sorted(omitted) for stage, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(identity['source_list_usage'])
    assert len(joint) == 1 and all(not row['play_accepted'] for row in joint.values())
    assert gaps['base'][0] == gaps['kaito'][0] == gaps['nethergoyf_only_projected'][0]
    assert gaps['both_projected'][0] == gaps['base'][0] + 1
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, owner['ticket'],
                                   backlog['identities'][NETHERGOYF]['ticket'], binding['path'],
                                   'data/reference-engines.json'}
    return {
        'base_commit': subprocess.check_output(['git', 'rev-parse', BASE], cwd=ROOT, text=True).strip(),
        'identity': KAITO,
        'generated_emblem_metadata': EMBLEM,
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'keyword_rule_bindings': identity['keyword_rule_bindings'],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': [len(compiled) - 1, len(compiled)],
        'compiled_names_missing_from_source_scanner': sorted(names - source_names.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(present) for stage, present in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: counts[0] for stage, counts in gaps.items()},
        'variant_counts_by_missing_identities': gaps,
        'copies_by_zone': {zone: sum(row[zone] for row in usage.values()) for zone in ('main', 'sideboard')},
        'affected_variants': len(usage),
        'joint_variant_gap': joint,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = audit(args.catalogue)
    with args.output.open('x') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write('\n')
