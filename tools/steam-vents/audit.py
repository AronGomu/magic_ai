"""Bind Steam Vents to its frozen Oracle row and measure the A01 definition gaps."""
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
from generate_c03_backlog import START, END

BASE = 'a4b49809fc06c373099652a8944090b93c97593f'
NAME = 'Steam Vents'
IDENTITY = '17039058-822d-409f-938c-b727a366ba63'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/graveyard_lands_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = (
    '119.4', '305.1', '305.2a', '305.4', '305.6', '305.7', '400.7',
    '605.1a', '605.3b', '614.1c', '614.12', '616.1', '701.23a', '701.23b',
    '701.24a', '704.3', '704.5a',
)


def audit():
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            baseline = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            expected = registrations(baseline)
            if path == REGISTRY:
                assert NAME not in expected
                expected.add(NAME)
            assert registrations((ROOT / path).read_text()) == expected
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage',
         ':(exclude)docs/coverage/c03/steam-vents/**'], cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    identity = pool['matrix'][IDENTITY]
    assert identity == backlog['identities'][IDENTITY]['frozen_matrix']
    assert identity['deck_selected'] and not identity['deck_limit_exception']
    assert not identity['keyword_rule_bindings'] and not backlog['identities'][IDENTITY]['semantic_references']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + row['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    face, = identity['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts')
    assert [row['oracle_text'] for row in identity['ability_review']] == face['oracle_text'].splitlines()

    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    registered = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert registered[NAME] == IDENTITY
    selected = set(pool['selected_card_ids'])
    after = set(registered.values()) & selected
    before = after - {IDENTITY}
    gaps = [Counter(), Counter()]
    affected = {}
    for variant_id, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if IDENTITY in ids:
            assert admission[variant_id]['scope_accepted'] and not admission[variant_id]['play_accepted']
            affected[variant_id] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if variant_id in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_before': sorted(pool['matrix'][cid]['name'] for cid in missing_before),
                'missing_after': sorted(pool['matrix'][cid]['name'] for cid in missing_after),
                'play_accepted': admission[variant_id]['play_accepted'],
            }
    assert sorted(affected) == identity['source_list_usage']
    now_one_gap = sorted(vid for vid, row in affected.items() if len(row['missing_after']) == 1)
    assert sorted(affected[vid]['missing_after'] for vid in now_one_gap) == [
        ['Engineered Explosives'], ['Ethereal Forager'],
    ]
    block = (ROOT / A01).read_text().split(START, 1)[1].split(END, 1)[0]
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
        'a01_generated_block_sha256': hash_bytes((START + block + END + '\n').encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants': affected,
        'newly_one_missing_definition_variants': now_one_gap,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        stream.write(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
