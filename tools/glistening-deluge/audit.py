"""Audit the frozen identity and compare seat-specific public checkpoints."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '16c7cb1c71ca044ed1f3bf38941ce572502c44af'
CARD = 'Glistening Deluge'
IDENTITY = '706833f7-af50-45bf-8f1d-d3a5a31cf2c8'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/glistening-deluge/windows.json'
RULE_NUMBERS = (
    '115.10a', '117.1a', '202.2', '202.3', '307.1', '400.7', '508.1',
    '514.2', '601.2c', '601.2h', '603.10a', '608.2c', '608.2n',
    '611.2a', '611.2c', '613.1e', '613.4c', '702.12b',
    '704.3', '704.4', '704.5d', '704.5f', '704.5g',
)
RELEASE_NOTES = 'https://magic.wizards.com/en/news/feature/march-of-the-machine-release-notes'


def compiled_names(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    card = backlog['identities'][IDENTITY]
    assert frozen == card['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not card['semantic_references']
    assert not frozen['keywords'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(row for row in read_cards(ROOT / binding['path'])
                  if row.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + row['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / card['ticket']).read_text()
    face, = frozen['faces']
    clause, = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert clause['face'] == 0 and clause['oracle_text'] == face['oracle_text']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    compiled = {'base': compiled_names(before), 'with_glistening_deluge': compiled_names(after)}
    assert [len(names) for names in compiled.values()] == [181, 182]
    assert compiled['with_glistening_deluge'] - compiled['base'] == {CARD}
    assert compiled['base'] < compiled['with_glistening_deluge']

    live = build()
    literal = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert literal[CARD] == IDENTITY and len(literal) == 179
    compiled_only = compiled['with_glistening_deluge'] - literal.keys()
    assert compiled_only == {'Rough', 'Tumble', 'Veil of Summer'}
    assert literal.keys() <= compiled['with_glistening_deluge']
    names_payload = json.dumps(sorted(literal), separators=(',', ':'), ensure_ascii=False).encode()

    selected = set(pool['selected_card_ids'])
    matched = {
        stage: {identity for identity in selected if names.intersection(
            [pool['matrix'][identity]['name'], *(face['name'] for face in pool['matrix'][identity]['faces'])])}
        for stage, names in compiled.items()
    }
    assert [len(values) for values in matched.values()] == [135, 136]
    assert matched['with_glistening_deluge'] - matched['base'] == {IDENTITY}
    selected_literal = selected.intersection(literal.values())
    assert matched['with_glistening_deluge'] - selected_literal == {pool['name_resolution']['veil of summer']}
    assert selected_literal <= matched['with_glistening_deluge']

    counts = {stage: Counter() for stage in matched}
    usage = set()
    copies = Counter()
    completed = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - definitions for stage, definitions in matched.items()}
        for stage, remaining in gaps.items():
            counts[stage][len(remaining)] += 1
        assert bool(gaps['with_glistening_deluge']) == bool(members - selected_literal)
        quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        if IDENTITY in members:
            usage.add(key)
            copies.update(quantity)
        if gaps['base'] == {IDENTITY}:
            decks = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
            assert decks == ['Dimir Tempo'] and not admission[key]['play_accepted']
            completed[key] = {
                'archetype': decks[0],
                'copies': quantity,
                'missing_definitions': {stage: sorted(remaining) for stage, remaining in gaps.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
    assert usage == set(frozen['source_list_usage'])
    assert len(pool['variants']) == 1595 and len(selected) == 745
    assert [count[0] for count in counts.values()] == [198, 200]
    assert len(completed) == 2 and len(usage) == 13 and copies == {'main': 0, 'sideboard': 26}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, card['ticket'], binding['path'], ENGINES, WINDOWS}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'identity': IDENTITY,
        'owner_ticket': card['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')},
        'rules_paragraphs_sha256': rule_hashes,
        'release_notes': RELEASE_NOTES,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_glistening_deluge': sha(after)},
        'turn_definitions': {stage: len(names) for stage, names in compiled.items()},
        'literal_source_scanner': {
            'before': len(literal) - 1, 'after': len(literal),
            'membership_sha256': sha256(names_payload).hexdigest(),
        },
        'compiled_names_missing_from_source_scanner': sorted(compiled_only),
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(values) for stage, values in matched.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': len(usage),
        'variants_completed_by_glistening_deluge': completed,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    names = {f'{window["name"]}-{seat}' for window in read(WINDOWS) for seat in ('One', 'Two')}
    pins = read(ENGINES)
    roots = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    revisions = {}
    for engine, directory in [('forge', forge), ('xmage', xmage)]:
        revision = (directory / 'revision').read_text().strip()
        assert revision == pins[engine]['revision']
        assert (directory / 'exit').read_text().strip() == '0'
        assert (directory / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        assert (directory / 'project-source.status').read_text() == ''
        assert (directory / 'project.revision').read_text() == (rust / 'project.revision').read_text()
        revisions[engine] = revision
    for directory in roots.values():
        assert {file.stem for file in directory.glob('*.json')} == names

    comparisons = {}
    differences = []
    for name in sorted(names):
        paths = {engine: directory / f'{name}.json' for engine, directory in roots.items()}
        traces = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
        comparisons[name] = {
            'checkpoints': traces['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in paths.items()},
        }
        for engine in revisions:
            expected, observed = traces['rust'], traces[engine]
            if observed != expected:
                differences.append({
                    'engine': engine,
                    'window': name,
                    'checkpoints': {key: observed.get(key) for key in sorted(observed.keys() | expected.keys())
                                    if observed.get(key) != expected.get(key)},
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
    cli = argparse.ArgumentParser(description=__doc__)
    commands = cli.add_subparsers(dest='mode', required=True)
    for mode, arguments in [('identity', ('before', 'after', 'output')),
                            ('compare', ('rust', 'forge', 'xmage', 'output'))]:
        command = commands.add_parser(mode)
        for argument in arguments:
            command.add_argument(argument, type=Path)
    args = cli.parse_args()
    result = (identity(args.before, args.after) if args.mode == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as stream:
        json.dump(result, stream, indent=2, sort_keys=True)
        stream.write('\n')
