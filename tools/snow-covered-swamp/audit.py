"""Verify the frozen Snow-Covered Swamp identity and compiled roster delta."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re

from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

CARD = 'Snow-Covered Swamp'
ORACLE_ID = 'd8239a86-7184-4005-ba1e-2dddcd756c47'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
RULE_NUMBERS = (
    '100.2a', '106.4', '107.4a', '116.2a', '117.1d', '118.9', '119.4', '202.3a',
    '205.4b', '205.4c', '205.4g', '207.2a', '305.1', '305.2', '305.3', '305.4',
    '305.6', '400.7', '601.2b', '601.2g', '601.2h', '605.1a', '605.3a', '605.3b',
    '701.23a', '701.23b', '701.24a', '704.5f',
)


def selected_identities(pool, names):
    return {
        identity for identity in pool['selected_card_ids']
        if names.intersection([pool['matrix'][identity]['name'],
                               *(face['name'] for face in pool['matrix'][identity]['faces'])])
    }


def audit(base, current):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][ORACLE_ID]
    owner = backlog['identities'][ORACLE_ID]
    assert frozen == owner['frozen_matrix'] and not frozen['whole_card_support_certified']
    assert frozen['deck_selected'] and frozen['deck_limit_exception']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    bound = frozen['oracle_source_binding']
    source = ROOT / bound['path']
    assert sha(source) == bound['file_sha256']
    oracle, = (row for row in read_cards(source) if row.get('oracle_id') == ORACLE_ID)
    assert bound['uri'].endswith('/' + oracle['id'])
    assert sha256(encoded(oracle)).hexdigest() == bound['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    clause, = frozen['ability_review']
    assert clause['oracle_text'] == face['oracle_text'] == '({T}: Add {B}.)'

    rules = (ROOT / RULES).read_bytes()
    assert sha256(rules).hexdigest() == pool['rules_source_hash']
    rule_hashes = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]+', rules, re.MULTILINE)
        rule_hashes[number] = sha256(paragraph).hexdigest()

    before, after = (json.loads(path.read_bytes()) for path in (base, current))
    before_names, after_names = set(before['cards']), set(after['cards'])
    assert after['cards'].pop(CARD) == before['cards']['Swamp'] == {'BasicLand': {'mana': 'Black'}}
    after['snow'].remove(CARD)
    assert before == after
    old_ids, new_ids = (selected_identities(pool, names) for names in (before_names, after_names))
    assert new_ids - old_ids == {ORACLE_ID}

    live = build()
    scanned = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert scanned[CARD] == ORACLE_ID
    assert after_names - scanned.keys() == {'Rough', 'Tumble', 'Veil of Summer'}
    assert not scanned.keys() - after_names
    scanned_ids = set(scanned.values()).intersection(pool['selected_card_ids'])
    assert new_ids - scanned_ids == {pool['name_resolution']['veil of summer']}

    old_gaps, new_gaps, copies = Counter(), Counter(), Counter()
    affected, complete = set(), {}
    assert pool['variants'] == backlog['variants']
    for key, variant in pool['variants'].items():
        members = variant['main'].keys() | variant['sideboard'].keys()
        old, new = members - old_ids, members - new_ids
        assert bool(new) == bool(members - scanned_ids)
        old_gaps[len(old)] += 1
        new_gaps[len(new)] += 1
        if ORACLE_ID not in members:
            continue
        affected.add(key)
        usage = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
        copies.update(usage)
        if not new:
            assert old == {ORACLE_ID} and admission[key]['scope_accepted'] and not admission[key]['play_accepted']
            complete[key] = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'copies_by_zone': usage,
                'missing_definitions_before': sorted(old),
                'missing_definitions_after': sorted(new),
                'play_accepted': admission[key]['play_accepted'],
            }
    assert affected == set(frozen['source_list_usage'])
    assert (old_gaps[0], new_gaps[0], len(complete)) == (192, 195, 3)
    inputs = (POOL, ADMISSION, BACKLOG, RULES, bound['path'], owner['ticket'], 'data/reference-engines.json')
    return {
        'oracle_id': ORACLE_ID,
        'oracle_source_binding': bound,
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')},
        'basic_deck_limit_exception': frozen['deck_limit_exception'],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in inputs},
        'compiled_definitions_sha256_before_after': [sha(base), sha(current)],
        'compiled_turn_definitions_before_after': [len(before_names), len(after_names)],
        'scanner_turn_definitions_before_after': [len(scanned) - 1, len(scanned)],
        'selected_identities': len(pool['selected_card_ids']),
        'compiled_selected_definitions_before_after': [len(old_ids), len(new_ids)],
        'scanner_selected_definitions_before_after': [len(scanned_ids) - 1, len(scanned_ids)],
        'frozen_variants': len(pool['variants']),
        'affected_variants': len(affected),
        'copies_by_zone': copies,
        'definition_complete_variants_before_after': [old_gaps[0], new_gaps[0]],
        'variant_counts_by_missing_identities_before_after': [old_gaps, new_gaps],
        'new_definition_complete_variants': complete,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('base', 'current', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = audit(args.base, args.current)
    with args.output.open('x') as stream:
        stream.write(encoded(result).decode())
