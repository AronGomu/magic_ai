"""Bind Watery Grave to its frozen Oracle identity and measure the roster delta."""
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

BASE = 'e99e46684ab76559b3cc7e0b7799681fd8ea34d9'
ORACLE_ID = 'fc9ec820-4245-4a96-b009-5308a818ca58'
NAME = 'Watery Grave'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
FAMILY = 'crates/mtg-cards/src/graveyard_lands_family.rs'
WINDOWS = 'fixtures/watery-grave/windows.json'
RULE_NUMBERS = (
    '107.5', '117.1d', '119.4', '202.3a', '305.1', '305.2a', '305.4', '305.6',
    '305.7', '400.7', '605.1a', '605.3b', '614.1c', '614.12', '614.12a',
    '614.12b', '616.1', '701.23a', '701.23b', '701.24a', '704.3', '704.5a',
)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def audit(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][ORACLE_ID]
    owner = backlog['identities'][ORACLE_ID]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not frozen['deck_limit_exception']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == ORACLE_ID and binding['uri'].endswith('/' + row['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert [row['oracle_text'] for row in frozen['ability_review']] == face['oracle_text'].splitlines()

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = hash_bytes(paragraph)

    live = build()
    for path in live['inputs']:
        if path.endswith('.rs'):
            before = registrations(git('show', f'{BASE}:{path}'))
            after = registrations((ROOT / path).read_text())
            assert (after - before, before - after) == ({NAME} if path == FAMILY else set(), set())
    scanned = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert scanned[NAME] == ORACLE_ID
    assert len(scanned) == 175
    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and len(compiled) == 178 and NAME in compiled

    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    registered = {identity for identity in selected
                  if names.intersection([pool['matrix'][identity]['name'],
                                         *(face['name'] for face in pool['matrix'][identity]['faces'])])}
    scanned_ids = selected.intersection(scanned.values())
    assert scanned_ids < registered and registered - scanned_ids == {pool['name_resolution']['veil of summer']}
    previous = registered - {ORACLE_ID}
    before_gaps, after_gaps, copies = Counter(), Counter(), Counter()
    affected, completed = set(), {}
    assert pool['variants'] == backlog['variants']
    for key, variant in pool['variants'].items():
        members = variant['main'].keys() | variant['sideboard'].keys()
        before, after = members - previous, members - registered
        assert bool(after) == bool(members - scanned_ids)
        assert (before == {ORACLE_ID}) == (members - (scanned_ids - {ORACLE_ID}) == {ORACLE_ID})
        before_gaps[len(before)] += 1
        after_gaps[len(after)] += 1
        if not after:
            assert admission[key]['scope_accepted'] and not admission[key]['play_accepted']
        if ORACLE_ID in members:
            affected.add(key)
            usage = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
            copies.update(usage)
            if not after:
                completed[key] = {
                    'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                    'copies_by_zone': usage,
                    'missing_definitions_before': sorted(before),
                    'missing_definitions_after': sorted(after),
                    'play_accepted': admission[key]['play_accepted'],
                }
    assert affected == set(frozen['source_list_usage'])
    assert (before_gaps[0], after_gaps[0], len(completed)) == (182, 185, 3)
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, WINDOWS, owner['ticket'],
                                   binding['path'], 'data/reference-engines.json'}
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'oracle_id': ORACLE_ID,
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: row[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')}
                    for row in frozen['ability_review']],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions_before_after': [len(compiled) - 1, len(compiled)],
        'scanner_turn_definitions_before_after': [len(scanned) - 1, len(scanned)],
        'selected_identities': len(selected),
        'compiled_selected_definitions_before_after': [len(previous), len(registered)],
        'scanner_selected_definitions_before_after': [len(scanned_ids) - 1, len(scanned_ids)],
        'frozen_variants': len(pool['variants']),
        'affected_variants': len(affected),
        'copies_by_zone': copies,
        'definition_complete_variants_before_after': [before_gaps[0], after_gaps[0]],
        'variant_counts_by_missing_identities_before_after': [before_gaps, after_gaps],
        'new_definition_complete_variants': completed,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalogue', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    with args.output.open('x') as stream:
        stream.write(json.dumps(audit(args.catalogue), ensure_ascii=False, indent=2, sort_keys=True) + '\n')
