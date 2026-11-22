"""Audit the compiled Hogaak registration and compare paired native projections."""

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

BASE = 'dcc083ca2eb9b8a0380c389406aab8886632aa10'
CARD = 'Hogaak, Arisen Necropolis'
IDENTITY = '97acd977-164d-49d5-b3a1-72e0d75c9016'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/hogaak/windows.json'
SEATS = ('One', 'Two')


def compiled(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / row['ticket']).read_text()
    assert not oracle.get('all_parts')
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    clauses = frozen['ability_review']
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert set(frozen['keywords']) == {'Convoke', 'Delve', 'Trample'}

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in ('107.4e', '202.3f', '302.6', '400.7', '601.2a', '601.2b',
                   '601.2f', '601.2g', '601.2h', '601.2i', '601.3', '702.19a',
                   '702.19b', '702.51a', '702.51b', '702.66a', '702.66b', '704.5j'):
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = sha256(line).hexdigest()

    base, current = compiled(before), compiled(after)
    assert current == base | {CARD}
    assert len(base) == 184 and len(current) == 185
    live = build()
    literal = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert literal[CARD] == IDENTITY
    assert current - literal.keys() == {'Rough', 'Tumble', 'Veil of Summer'}
    assert literal.keys() <= current
    literal_hash = sha256(encoded(sorted(literal.items()))).hexdigest()

    selected = set(pool['selected_card_ids'])

    def membership(names):
        return {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    base_ids, current_ids = membership(base), membership(current)
    assert len(selected) == 745 and len(base_ids) == 138 and current_ids - base_ids == {IDENTITY}
    siblings = {pool['name_resolution'][name.lower()] for name in ('Dryad Arbor', 'Dark Matter Manipulator')}
    assert not current_ids.intersection(siblings)
    counts = [Counter(), Counter()]
    copies = Counter()
    affected = {}
    joint = []
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        old, new = members - base_ids, members - current_ids
        counts[0][len(old)] += 1
        counts[1][len(new)] += 1
        if IDENTITY not in members:
            continue
        quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(quantity)
        assert not admission[key]['play_accepted']
        affected[key] = {
            'copies': quantity,
            'missing_before': len(old),
            'missing_after': len(new),
        }
        if new == siblings:
            assert old == siblings | {IDENTITY}
            joint.append(key)

    assert len(pool['variants']) == 1595 and len(joint) == 71
    assert counts[0][0] == counts[1][0] == 205
    assert set(joint) <= set(backlog['decks']['Hogaak Tempo']['variants'])
    assert affected.keys() == set(frozen['source_list_usage'])
    assert len(affected) == 154 and copies == {'main': 561, 'sideboard': 10}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, ENGINES, WINDOWS, row['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'identity': IDENTITY,
        'owner_ticket': row['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': clauses,
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_hogaak': sha(after)},
        'registered_definitions': {'base': len(base), 'with_hogaak': len(current)},
        'literal_registration_count': len(literal),
        'literal_membership_sha256': literal_hash,
        'selected_identities': len(selected),
        'selected_definitions': {'base': len(base_ids), 'with_hogaak': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': counts[0][0], 'with_hogaak': counts[1][0]},
        'missing_definition_histograms': {'base': counts[0], 'with_hogaak': counts[1]},
        'copies_by_zone': copies,
        'affected_variants': affected,
        'variant_ids_requiring_exactly_hogaak_and_siblings': sorted(joint),
        'remaining_identities_for_those_variants': {key: pool['matrix'][key]['name'] for key in sorted(siblings)},
        'qualification_granted': False,
    }


def differences(expected, actual, path=''):
    if isinstance(expected, dict) and isinstance(actual, dict) and expected.keys() == actual.keys():
        return {key: delta for field in expected
                for key, delta in differences(expected[field], actual[field], f'{path}.{field}').items()}
    return {} if expected == actual else {path.lstrip('.'): {'rust': expected, 'native': actual}}


def comparison(rust, forge, xmage):
    directories = {'rust': rust, 'forge': forge, 'xmage': xmage}
    pins = read(ENGINES)
    revisions = {}
    for engine, directory in directories.items():
        assert (directory / 'exit').read_text().strip() == '0'
        assert not (directory / 'project-source.status').read_text()
        commit, tree = (directory / 'project.revision').read_text().splitlines()
        assert tree == subprocess.check_output(['git', 'rev-parse', f'{commit}^{{tree}}'],
                                               cwd=ROOT, text=True).strip()
        revisions[engine] = commit
        if engine != 'rust':
            assert read(directory / 'input.json') == read(WINDOWS)
            assert (directory / 'revision').read_text().strip() == pins[engine]['revision']
            subprocess.run(['git', 'diff', '--exit-code', revisions['rust'], commit, '--',
                            WINDOWS, ENGINES, 'tools/hogaak/run-native.sh', f'tools/hogaak/{engine}'],
                           cwd=ROOT, check=True)
    projections = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    names = {f"{row['name']}-{seat}.json" for row in read(WINDOWS) for seat in SEATS}
    rows = []
    for name in sorted(names):
        paths = {engine: directory / name for engine, directory in projections.items()}
        values = {engine: read(path) for engine, path in paths.items()}
        delta = {engine: differences(values['rust'], values[engine]) for engine in ('forge', 'xmage')}
        rows.append({
            'window': Path(name).stem,
            'sha256': {engine: sha(path) for engine, path in paths.items()},
            'differences': delta,
        })
    return {
        'project_commits': revisions,
        'windows_sha256': sha(ROOT / WINDOWS),
        'native_pins': {engine: pins[engine]['revision'] for engine in ('forge', 'xmage')},
        'matches_by_engine': {engine: sum(not row['differences'][engine] for row in rows)
                              for engine in ('forge', 'xmage')},
        'windows': rows,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for command, paths in [('identity', ('before', 'after')), ('compare', ('rust', 'forge', 'xmage'))]:
        subcommand = commands.add_parser(command)
        for path in (*paths, 'output'):
            subcommand.add_argument(path, type=Path)
    args = parser.parse_args()
    result = (identity(args.before, args.after) if args.command == 'identity'
              else comparison(args.rust, args.forge, args.xmage))
    args.output.write_text(json.dumps(result, sort_keys=True, indent=2, ensure_ascii=False) + '\n')
