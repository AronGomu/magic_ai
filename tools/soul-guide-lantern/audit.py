"""Bind Lantern to its frozen Oracle object and measure the independent and joint roster impact."""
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

BASE = '13046579c7a3213311100575ce4ec1398b4f001b'
LANTERN = '1b5e6560-ff2e-4475-96cb-63f64c8a86db'
BLOOD_MOON = '94fac5fe-97d5-4c12-a80c-8efff9d853ae'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/soul_guide_lantern_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{LANTERN}.md'
RULE_NUMBERS = ('109.2', '113.7a', '115.1c', '117.1b', '121.1', '301.1', '302.6',
                '400.7', '404.1', '406.2', '601.2c', '601.2f', '601.2g', '601.2h',
                '602.2b', '603.3d', '608.2b', '614.6', '701.13a', '701.17a')


def audit():
    live = build()
    assert REGISTRY in live['inputs']
    assert registrations((ROOT / REGISTRY).read_text()) == {'Soul-Guide Lantern'}
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', BACKLOG],
        cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][LANTERN]
    row = backlog['identities'][LANTERN]
    assert identity == row['frozen_matrix']
    assert identity['deck_selected'] and not identity['deck_limit_exception']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == LANTERN and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert face['keywords'] == [] and not oracle.get('all_parts') and not row['semantic_references']
    printed = face['oracle_text'].splitlines()
    reviewed = {ability['oracle_text']: ability for ability in identity['ability_review']}
    assert sorted(printed) == sorted(reviewed)
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    by_name = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert by_name['Soul-Guide Lantern'] == LANTERN
    selected = set(pool['selected_card_ids'])
    current = set(by_name.values()) & selected
    baseline = current - {LANTERN, BLOOD_MOON}
    assert len(baseline) == 116
    stages = {
        'base': baseline,
        'with_lantern': baseline | {LANTERN},
        'with_blood_moon': baseline | {BLOOD_MOON},
        'with_both': baseline | {LANTERN, BLOOD_MOON},
    }
    histograms = {stage: Counter() for stage in stages}
    usage = set()
    copies = Counter()
    joint = {}
    for variant_id, variant in pool['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        missing = {stage: cards - registered for stage, registered in stages.items()}
        for stage, gaps in missing.items():
            histograms[stage][len(gaps)] += 1
        if LANTERN in cards:
            usage.add(variant_id)
            copies.update({zone: variant[zone].get(LANTERN, 0) for zone in ('main', 'sideboard')})
        if missing['base'] == {LANTERN, BLOOD_MOON}:
            names = {identity: pool['matrix'][identity]['faces'][0]['name']
                     for identity in missing['base']}
            joint[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items()
                                     if variant_id in deck['variants']),
                'copies': {zone: {name: variant[zone].get(identity, 0) for identity, name in names.items()}
                           for zone in ('main', 'sideboard')},
                'missing_definitions': {stage: sorted(names[i] for i in gaps)
                                        for stage, gaps in missing.items()},
                'scope_accepted': admission[variant_id]['scope_accepted'],
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert usage == set(identity['source_list_usage'])
    assert len(joint) == 1 and all(v['scope_accepted'] and not v['play_accepted'] for v in joint.values())
    complete = {stage: counts[0] for stage, counts in histograms.items()}
    assert list(complete.values()) == [127, 127, 127, 128]

    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, A01, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'oracle_id': LANTERN,
        'oracle_source_binding': binding,
        'face': face,
        'paragraphs': [{k: reviewed[text][k] for k in ('face', 'paragraph_id', 'oracle_text')}
                       for text in printed],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'selected_identities': len(selected),
        'selected_definitions_by_stage': {stage: len(ids) for stage, ids in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_by_stage': complete,
        'variant_counts_by_missing_identities': histograms,
        'affected_variants': len(usage),
        'copies_in_frozen_variants': copies,
        'joint_variant': joint,
        'blood_moon_registered_in_this_checkout': BLOOD_MOON in current,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    result = audit()
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True) + '\n')
