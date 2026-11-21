"""Bind Into the Flood Maw and Fish to their frozen records and count roster gaps."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from counterbalance.audit import dependencies_block
from freeze_selected_pool import sha as hash_bytes

BASE = '50309586d75a909b5381c5f5d9426293ac5242b7'
MAW = '8cb36a67-9206-4665-a03f-64f52ba559c4'
FISH = 'bdb03306-355c-41e5-96bc-f60483e59b2a'
NAMES = {MAW: 'Into the Flood Maw', FISH: 'Fish Token'}
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
REGISTRY = 'crates/mtg-cards/src/interaction_family.rs'
A01 = 'tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md'


def at_base(path):
    return subprocess.check_output(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, text=True)


def audit():
    live = build()
    frozen = {POOL, ADMISSION, BACKLOG, RULES, PINS, *live['inputs']} - {REGISTRY}
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *sorted(frozen)], cwd=ROOT, check=True)
    before_names = registrations(at_base(REGISTRY))
    added = set(NAMES.values())
    assert not before_names & added
    assert registrations((ROOT / REGISTRY).read_text()) == before_names | added
    block = dependencies_block((ROOT / A01).read_text())
    assert block == dependencies_block(at_base(A01))

    pool, backlog, admission = read(POOL), read(BACKLOG), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    assert MAW in selected and FISH not in selected and FISH in pool['dependency_ids']
    assert FISH in backlog['identities'][MAW]['semantic_references']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    gift_rules = re.findall(rb'^702\.174[^\r\n]*', (ROOT / RULES).read_bytes(), flags=re.MULTILINE)
    assert len(gift_rules) == 13
    identities = {}
    for oracle_id, runtime_name in NAMES.items():
        row = pool['matrix'][oracle_id]
        assert row == backlog['identities'][oracle_id]['frozen_matrix']
        binding = row['oracle_source_binding']
        source = ROOT / binding['path']
        assert sha(source) == binding['file_sha256']
        oracle = next(obj for obj in read_cards(source)
                      if obj.get('oracle_id') == oracle_id and binding['uri'].endswith('/' + obj['id']))
        assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == row['oracle_object_hash']
        face, = row['faces']
        assert {k: oracle[k] for k in face} == face
        assert row['deck_selected'] == (oracle_id == MAW)
        identities[oracle_id] = {
            'runtime_name': runtime_name,
            'selected_playable': row['deck_selected'],
            'oracle_source_binding': binding,
            'face': face,
            'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
                           for p in row['ability_review']],
            'frozen_keyword_rule_bindings': row['keyword_rule_bindings'],
        }

    definitions = {r['name']: r['oracle_id'] for r in live['cards'] if r['definition_registered']}
    assert definitions[NAMES[MAW]] == MAW
    assert NAMES[FISH] in definitions and definitions[NAMES[FISH]] is None
    after = set(definitions.values()) & selected
    before = after - {MAW}
    gaps = [Counter(), Counter()]
    usage = {zone: Counter() for zone in ('main', 'sideboard')}
    affected, completed = [], {}
    for key, variant in pool['variants'].items():
        ids = set(variant['main']) | set(variant['sideboard'])
        assert FISH not in ids
        missing_before, missing_after = ids - before, ids - after
        gaps[0][len(missing_before)] += 1
        gaps[1][len(missing_after)] += 1
        if MAW not in ids:
            continue
        affected.append(key)
        copies = {zone: variant[zone].get(MAW, 0) for zone in usage}
        for zone, count in copies.items():
            usage[zone][count] += 1
        assert not admission[key]['play_accepted']
        if not missing_after:
            assert missing_before == {MAW}
            completed[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': copies,
                'play_accepted': admission[key]['play_accepted'],
            }
    assert sorted(affected) == pool['matrix'][MAW]['source_list_usage']
    return {
        'base_commit': BASE,
        'identities': identities,
        'gift_rules': [line.split(maxsplit=1)[0].decode() for line in gift_rules],
        'gift_rule_paragraphs_sha256': hash_bytes(b'\n'.join(gift_rules)),
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(frozen | {REGISTRY})},
        'a01_generated_block_sha256': hash_bytes(block.encode()),
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [counts[0] for counts in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variant_count': len(affected),
        'affected_variant_copy_counts': usage,
        'completed_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
