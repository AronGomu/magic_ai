"""Audit the frozen identity and compare checkpoints from the three engines."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

CARD = 'Feed the Swarm'
IDENTITY = '5825997b-10d7-4a36-972c-a80ddd90b8ed'
BASE = '5420fe083dbde388d8b73d81cbd37cf9b4b6649f'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/feed-the-swarm/windows.json'
SEATS = ('One', 'Two')


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['deck_limit_exception'] and not frozen['keywords']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert not oracle.get('all_parts')
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    clause, = frozen['ability_review']
    assert clause['oracle_text'] == face['oracle_text']

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in ('109.5', '119.3', '202.3', '202.3a', '202.3b', '202.3e', '307.1',
                   '400.7', '601.2c', '601.2f', '601.2g', '601.2h', '608.2b', '608.2c',
                   '608.2h', '701.8a', '701.8c', '702.12b', '704.5a'):
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = sha256(line).hexdigest()

    selected = set(pool['selected_card_ids'])

    def membership(path):
        names = path.read_text().splitlines()
        assert names == sorted(set(names))
        names = set(names)
        return names, {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    base, base_ids = membership(before)
    current, current_ids = membership(after)
    assert current == base | {CARD} and len(base) == 187 and len(current) == 188
    assert len(selected) == 745 and len(base_ids) == 141 and current_ids - base_ids == {IDENTITY}
    counts = [Counter(), Counter()]
    affected = {}
    complete = []
    copies = Counter()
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
            'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
            'remaining_identities': {identity: pool['matrix'][identity]['name'] for identity in sorted(new)},
        }
        if old == {IDENTITY}:
            complete.append(key)
    assert len(pool['variants']) == 1595 and counts[0][0] == 277 and counts[1][0] == 284
    assert affected.keys() == set(frozen['source_list_usage'])
    assert len(affected) == 13 and len(complete) == 7 and copies == {'main': 0, 'sideboard': 17}
    return {
        'base_commit': BASE,
        'source_commit': git('rev-parse', 'HEAD'),
        'identity': IDENTITY,
        'owner_ticket': row['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': clause,
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {name: sha(ROOT / name) for name in (POOL, ADMISSION, BACKLOG, RULES, ENGINES, WINDOWS, row['ticket'])},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'registered_definitions': {'base': len(base), 'current': len(current)},
        'selected_identities': len(selected),
        'registered_selected_identities': {'base': len(base_ids), 'current': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': counts[0][0], 'current': counts[1][0]},
        'missing_definition_histograms': {'base': counts[0], 'current': counts[1]},
        'copies_by_zone': copies,
        'affected_variants': affected,
        'new_definition_complete_variant_ids': sorted(complete),
        'production_admission_granted': False,
        'qualification_granted': False,
    }


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    directories = {'rust': rust, 'forge': forge, 'xmage': xmage}
    revisions = {}
    for engine, directory in directories.items():
        assert (directory / 'exit').read_text().strip() == '0'
        assert not (directory / 'project-source.status').read_text()
        commit, tree = (directory / 'project.revision').read_text().splitlines()
        assert tree == git('rev-parse', f'{commit}^{{tree}}')
        revisions[engine] = commit
        if engine != 'rust':
            assert (directory / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
            assert (directory / 'revision').read_text().strip() == pins[engine]['revision']
            assert not git('diff', '--name-only', revisions['rust'], commit, '--',
                           'crates', 'Cargo.lock', 'Cargo.toml', WINDOWS, ENGINES)
            assert sha(directory / 'adapter.java') == sha256(subprocess.check_output(
                ['git', 'show', f'{commit}:tools/feed-the-swarm/{engine}/MagicAiFeedTheSwarmTest.java'],
                cwd=ROOT)).hexdigest()
    projections = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    filenames = {f"{row['name']}-{seat}.json" for row in read(WINDOWS) for seat in SEATS}
    for directory in projections.values():
        assert {path.name for path in directory.glob('*.json')} == filenames
    windows = []
    for name in sorted(filenames):
        paths = {engine: directory / name for engine, directory in projections.items()}
        values = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
        differences = {engine: {field: {'rust': values['rust'].get(field), 'native': value.get(field)}
                                for field in sorted(set(values['rust']) | set(value))
                                if values['rust'].get(field) != value.get(field)}
                       for engine, value in values.items() if engine != 'rust'}
        windows.append({'window': Path(name).stem,
                        'sha256': {engine: sha(path) for engine, path in paths.items()},
                        'differences': differences})
    return {
        'project_commits': revisions,
        'windows_sha256': sha(ROOT / WINDOWS),
        'native_pins': {engine: pins[engine]['revision'] for engine in ('forge', 'xmage')},
        'matches_by_engine': {engine: sum(not row['differences'][engine] for row in windows)
                              for engine in ('forge', 'xmage')},
        'windows': windows,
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
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as output:
        output.write(json.dumps(result, sort_keys=True, indent=2, ensure_ascii=False) + '\n')
