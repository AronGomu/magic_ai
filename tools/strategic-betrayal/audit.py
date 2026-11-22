"""Verify the frozen Strategic Betrayal identity, roster delta, and native comparisons."""

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, registrations, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = '534bec4a9d31b83858b5b61a2138b83ba857ed7c'
IDENTITY = '0127c13f-7b0f-44c3-8b35-97f306c5f239'
CARD = 'Strategic Betrayal'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/strategic-betrayal/windows.json'
FAMILY = 'crates/mtg-cards/src/spells_tokens_family.rs'
RULE_NUMBERS = (
    '101.3', '109.5', '111.7', '115.1a', '115.10a', '117.1a', '202.3',
    '307.1', '400.3', '400.7', '404.1', '406.3', '601.2c', '601.2h', '603.10a',
    '608.2b', '608.2c', '608.2d', '613.1b', '613.1d', '614.1a', '701.13a', '702.11b', '702.11c',
    '704.4', '704.5d', '704.5m', '707.10', '707.10c',
)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def compiled_names(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not owner['semantic_references']
    assert not frozen['keywords'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clause, = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert clause['face'] == 0 and clause['oracle_text'] == face['oracle_text']

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = hash_bytes(line)

    compiled = {'base': compiled_names(before), 'with_betrayal': compiled_names(after)}
    assert [len(names) for names in compiled.values()] == [179, 180]
    assert compiled['with_betrayal'] == compiled['base'] | {CARD} and CARD not in compiled['base']
    live = build()
    literal = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert literal[CARD] == IDENTITY and len(literal) == 177
    assert registrations((ROOT / FAMILY).read_text()) == registrations(git('show', f'{BASE}:{FAMILY}')) | {CARD}
    compiled_only = {'Rough', 'Tumble', 'Veil of Summer'}
    assert compiled['with_betrayal'] - literal.keys() == compiled_only
    assert literal.keys() <= compiled['with_betrayal']
    names_payload = json.dumps(sorted(literal), separators=(',', ':'), ensure_ascii=False).encode()

    selected = set(pool['selected_card_ids'])
    matched = {}
    for stage, names in compiled.items():
        matched[stage] = {card for card in selected if names.intersection(
            [pool['matrix'][card]['name'], *(face['name'] for face in pool['matrix'][card]['faces'])])}
    assert [len(values) for values in matched.values()] == [133, 134]
    assert matched['with_betrayal'] - matched['base'] == {IDENTITY}
    selected_literal = selected.intersection(literal.values())
    assert matched['with_betrayal'] - selected_literal == {pool['name_resolution']['veil of summer']}
    assert selected_literal <= matched['with_betrayal']

    counts = {stage: Counter() for stage in matched}
    usage = set()
    copies = Counter()
    completed = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - cards for stage, cards in matched.items()}
        for stage, remaining in gaps.items():
            counts[stage][len(remaining)] += 1
        assert bool(gaps['with_betrayal']) == bool(members - selected_literal)
        variant_copies = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        if IDENTITY in members:
            usage.add(key)
            copies.update(variant_copies)
        if gaps['base'] == {IDENTITY}:
            archetypes = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
            assert archetypes == ['Dimir Tempo'] and not admission[key]['play_accepted']
            completed[key] = {
                'archetype': archetypes[0],
                'copies': variant_copies,
                'missing_definitions': {stage: sorted(remaining) for stage, remaining in gaps.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert usage == set(frozen['source_list_usage'])
    assert len(pool['variants']) == 1595 and len(selected) == 745
    assert [count[0] for count in counts.values()] == [192, 195]
    assert len(completed) == 3 and len(usage) == 7 and copies == {'main': 3, 'sideboard': 4}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, owner['ticket'], binding['path'], WINDOWS, ENGINES}
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'identity': IDENTITY,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')},
        'rules_paragraphs_sha256': rule_hashes,
        'release_notes': 'https://magic.wizards.com/en/news/feature/tarkir-dragonstorm-release-notes',
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_betrayal': sha(after)},
        'turn_definitions': {stage: len(names) for stage, names in compiled.items()},
        'literal_source_scanner': {'before': len(literal) - 1, 'after': len(literal), 'membership_sha256': hash_bytes(names_payload)},
        'compiled_names_missing_from_source_scanner': sorted(compiled_only),
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(values) for stage, values in matched.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': len(usage),
        'variants_completed_by_betrayal': completed,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    names = {f'{window["name"]}-{seat}' for window in read(WINDOWS) for seat in ('One', 'Two')}
    pins = read(ENGINES)
    directories = {'rust': rust}
    revisions = {}
    for engine, output in [('forge', forge), ('xmage', xmage)]:
        revision = (output / 'revision').read_text().strip()
        assert revision == pins[engine]['revision']
        assert (output / 'exit').read_text().strip() == '0'
        assert (output / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        assert (output / 'project-source.status').read_text() == ''
        directories[engine] = output / 'projection'
        revisions[engine] = revision
    for directory in directories.values():
        assert {file.stem for file in directory.glob('*.json')} == names
    comparisons = {}
    differences = []
    for name in sorted(names):
        paths = {engine: directory / f'{name}.json' for engine, directory in directories.items()}
        raw = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
        comparisons[name] = {
            'checkpoints': raw['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in paths.items()},
        }
        for engine in revisions:
            if raw[engine] != raw['rust']:
                mismatched = sorted(key for key in raw[engine].keys() | raw['rust'].keys()
                                    if raw[engine].get(key) != raw['rust'].get(key))
                differences.append({
                    'engine': engine,
                    'window': name,
                    'checkpoints': {key: raw[engine].get(key) for key in mismatched},
                })
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'reference_revisions': revisions,
        'windows_with_seats': len(names),
        'native_comparisons_matched': len(names) * len(revisions) - len(differences),
        'native_differences': differences,
        'comparisons': comparisons,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest='mode', required=True)
    for mode, arguments in [('identity', ('before', 'after', 'output')),
                            ('compare', ('rust', 'forge', 'xmage', 'output'))]:
        command = modes.add_parser(mode)
        for argument in arguments:
            command.add_argument(argument, type=Path)
    args = parser.parse_args()
    result = (identity(args.before, args.after) if args.mode == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as stream:
        json.dump(result, stream, indent=2, sort_keys=True)
        stream.write('\n')
