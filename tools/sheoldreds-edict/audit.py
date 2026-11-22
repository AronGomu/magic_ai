"""Bind the Edict implementation to the frozen roster and compare native windows."""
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

BASE = 'b99c940bd7ec4a40dd11e32ad00b0b9ed7e115f4'
EDICT = '217062f5-96f1-454c-9507-17f34ef37070'
NAME = "Sheoldred's Edict"
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/sheoldreds-edict/windows.json'
FAMILY = 'crates/mtg-cards/src/spells_tokens_family.rs'
RULE_NUMBERS = (
    '101.3', '101.4', '111.6', '115.10a', '117.1a', '117.2e', '117.5',
    '202.2', '202.3', '400.3', '400.7', '601.2b', '601.2c', '601.2h',
    '603.6c', '603.10a', '608.2d', '611.3a', '614.1a', '614.6',
    '700.2', '700.4', '701.21a', '702.11b', '702.12b',
    '704.4', '704.5d', '704.5e', '707.10',
)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def identity(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][EDICT]
    owner = backlog['identities'][EDICT]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == EDICT and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clauses = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled
    assert len(compiled) == 176
    live = build()
    source_names = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert source_names[NAME] == EDICT
    assert registrations((ROOT / FAMILY).read_text()) == registrations(git('show', f'{BASE}:{FAMILY}')) | {NAME}
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    compiled_selected = {
        card for card in selected
        if names.intersection([pool['matrix'][card]['name'], *(face['name'] for face in pool['matrix'][card]['faces'])])
    }
    present = selected.intersection(source_names.values())
    assert compiled_selected - present == {pool['name_resolution']['veil of summer']}
    assert present <= compiled_selected
    stages = {'base': present - {EDICT}, 'edict': present}
    gaps = {stage: Counter() for stage in stages}
    usage, complete = {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {stage: members - available for stage, available in stages.items()}
        # The scanner omits Veil of Summer. Both sources must agree on which
        # variants gain their last definition in this change.
        assert (missing['base'] == {EDICT}) == (members - (compiled_selected - {EDICT}) == {EDICT})
        assert bool(missing['edict']) == bool(members - compiled_selected)
        for stage, omitted in missing.items():
            gaps[stage][len(omitted)] += 1
        if EDICT not in members:
            continue
        copies = {zone: variant[zone].get(EDICT, 0) for zone in ('main', 'sideboard')}
        usage[key] = copies
        if missing['base'] == {EDICT}:
            assert not admission[key]['play_accepted']
            complete[key] = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'edict_copies': copies,
                'missing_definitions': {stage: sorted(omitted) for stage, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert set(usage) == set(frozen['source_list_usage'])
    assert len(complete) == gaps['edict'][0] - gaps['base'][0] == 10
    assert [len(stages['base']), gaps['base'][0]] == [128, 162]
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, owner['ticket'], binding['path'], WINDOWS, ENGINES}
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'identity': EDICT,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': [len(compiled) - 1, len(compiled)],
        'compiled_names_missing_from_source_scanner': sorted(names - source_names.keys()),
        'selected_identities': len(selected),
        'selected_definitions_by_source_scanner': {stage: len(available) for stage, available in stages.items()},
        'selected_definitions_by_compiled_catalogue': {'base': len(compiled_selected) - 1, 'edict': len(compiled_selected)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: counts[0] for stage, counts in gaps.items()},
        'variant_counts_by_missing_identities': gaps,
        'copies_by_zone': {zone: sum(row[zone] for row in usage.values()) for zone in ('main', 'sideboard')},
        'affected_variants': len(usage),
        'variants_completed_by_edict': complete,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    names = {f'{window["name"]}-{seat}' for window in read(WINDOWS) for seat in ('One', 'Two')}
    directories = {'rust': rust}
    revisions = {}
    for engine, output in [('forge', forge), ('xmage', xmage)]:
        revision = (output / 'revision').read_text().strip()
        assert revision == pins[engine]['revision']
        assert (output / 'exit').read_text().strip() == '0'
        assert (output / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        directories[engine] = output / 'projection'
        revisions[engine] = revision
    for directory in directories.values():
        assert {path.stem for path in directory.glob('*.json')} == names
    comparisons = {}
    for name in sorted(names):
        paths = {engine: directory / f'{name}.json' for engine, directory in directories.items()}
        projected = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
        for engine in revisions:
            assert projected[engine] == projected['rust'], (name, engine, projected)
        comparisons[name] = {
            'checkpoints': projected['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in paths.items()},
        }
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'reference_revisions': revisions,
        'windows_with_seats': len(names),
        'native_comparisons_matched': len(names) * len(revisions),
        'comparisons': comparisons,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest='mode', required=True)
    roster = modes.add_parser('identity')
    roster.add_argument('catalogue', type=Path)
    roster.add_argument('output', type=Path)
    comparison = modes.add_parser('compare')
    for argument in ('rust', 'forge', 'xmage', 'output'):
        comparison.add_argument(argument, type=Path)
    args = parser.parse_args()
    result = (identity(args.catalogue) if args.mode == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write('\n')
