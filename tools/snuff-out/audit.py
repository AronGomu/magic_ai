"""Bind Snuff Out to frozen Oracle and count definition-complete A01 variants."""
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

BASE = 'fdd69a93741854bf850453588209ac54ac260af3'
CARD = 'Snuff Out'
IDENTITY = '324824cb-f938-401c-b9b5-d8908b431ef0'
SPELLBOMB = 'b713e49f-1b13-42d1-91f2-cc7a579e7614'
REGISTRY = 'crates/mtg-cards/src/spells_tokens_family.rs'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
TICKET = f'tickets/parallel-implementation/selected/card-{IDENTITY}.md'
RULE_NUMBERS = ('115.1a', '117.1a', '118.3b', '118.4', '118.9a', '118.9c', '118.9d',
                '202.2', '202.2b', '202.2c', '202.3', '205.3i', '305.6', '305.7',
                '400.7', '601.2b', '601.2c', '601.2f', '601.2g', '601.2h', '608.2b',
                '613.1d', '613.1e', '614.6', '701.8a', '701.19c', '702.12b', '704.5a')


def audit(catalogue):
    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            original = subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)
            added = {CARD} if path == REGISTRY else set()
            assert registrations((ROOT / path).read_text()) == registrations(original) | added, path
    subprocess.run(
        ['git', 'diff', '--quiet', BASE, '--', 'data', 'tickets', 'docs/coverage', 'docs/baselines',
         'docs/r01', 'docs/s02-selected-pool', ':(exclude)docs/coverage/c03/snuff-out/**'],
        cwd=ROOT, check=True,
    )

    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    matrix = pool['matrix']
    identity = matrix[IDENTITY]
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
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert all(clause['face'] == 0 for clause in clauses)
    assert not identity['keyword_rule_bindings'] and not identity['deck_limit_exception']
    assert not owner['semantic_references']
    ticket = (ROOT / TICKET).read_text()
    assert binding['object_sha256'] in ticket and all(clause['paragraph_id'] in ticket for clause in clauses)
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and CARD in compiled
    names = set(compiled)
    source_names = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert source_names[CARD] == IDENTITY
    selected = set(pool['selected_card_ids'])
    current = {oid for oid in selected if {matrix[oid]['name'], matrix[oid]['faces'][0]['name']} & names}
    assert IDENTITY in current and SPELLBOMB not in current and matrix[SPELLBOMB]['name'] == 'Nihil Spellbomb'
    stages = {
        'base': current - {IDENTITY},
        'with_snuff_out': current,
        'with_both': current | {SPELLBOMB},
    }
    gap_counts = {name: Counter() for name in stages}
    affected, complete_now, complete_with_spellbomb = {}, [], []
    for key, variant in sorted(pool['variants'].items()):
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {stage: members - definitions for stage, definitions in stages.items()}
        for stage, gaps in missing.items():
            gap_counts[stage][len(gaps)] += 1
        if IDENTITY not in members:
            continue
        assert admission[key]['resolved'] == variant and admission[key]['scope_accepted']
        affected[key] = {
            'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
            'missing_after_snuff_out': sorted(matrix[oid]['name'] for oid in missing['with_snuff_out']),
            'frozen_play_accepted': admission[key]['play_accepted'],
        }
        if not missing['with_snuff_out']:
            complete_now.append(key)
        elif not missing['with_both']:
            complete_with_spellbomb.append(key)
    assert set(affected) == set(identity['source_list_usage'])
    assert len(complete_now) == 3 and len(complete_with_spellbomb) == 24
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, TICKET, 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'name': CARD,
        'oracle_id': IDENTITY,
        'oracle_source_binding': binding,
        'face': face,
        'clauses': clauses,
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': {'base': len(compiled) - 1, 'with_snuff_out': len(compiled)},
        'compiled_names_missing_from_source_scanner': sorted(names - source_names.keys()),
        'source_scanner_names_missing_from_compiled': sorted(source_names.keys() - names),
        'definition_basis': 'Compiled turn catalogue matched to frozen canonical and front-face names',
        'with_both_basis': 'Projected registration of Snuff Out and Nihil Spellbomb',
        'selected_identities': len(selected),
        'selected_definitions': {name: len(definitions) for name, definitions in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {name: counts[0] for name, counts in gap_counts.items()},
        'variant_counts_by_missing_identities': gap_counts,
        'newly_definition_complete': complete_now,
        'snuff_out_variants_completed_with_spellbomb': complete_with_spellbomb,
        'snuff_out_variants': affected,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(args.catalogue), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
