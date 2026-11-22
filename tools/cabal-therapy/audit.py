"""Bind Cabal Therapy's frozen Oracle and roster, and compare the shared native windows."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from xml.etree import ElementTree

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '5420fe083dbde388d8b73d81cbd37cf9b4b6649f'
CARD = 'Cabal Therapy'
IDENTITY = '018107d1-ebf7-4657-bc91-c8374af55cc5'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/cabal-therapy/windows.json'
LAND_NAMES = 'data/oracle/land-only-card-names.json'
SEATS = ('One', 'Two')


def compiled(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True).strip()


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['deck_limit_exception'] and frozen['keywords'] == ['Flashback']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / row['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    clauses = frozen['ability_review']
    assert [clause['oracle_text'] for clause in clauses] == face['oracle_text'].splitlines()
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in ('117.1a', '201.3a', '201.4', '201.4a', '201.4b', '201.4d', '201.4f',
                   '400.7', '404.3', '601.2a', '601.2b', '601.2c', '601.2f', '601.2h',
                   '608.2b', '608.2d', '608.2n', '616.1', '701.9a', '701.20a', '701.21a', '702.34a'):
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = sha256(line).hexdigest()

    base, current = compiled(before), compiled(after)
    assert current == base | {CARD} and len(base) == 187
    selected = set(pool['selected_card_ids'])

    def matching(names):
        return {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    base_ids, current_ids = matching(base), matching(current)
    assert len(base_ids) == 141 and current_ids - base_ids == {IDENTITY}
    counts = [Counter(), Counter()]
    copies = Counter()
    affected = {}
    complete = []
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        old, new = members - base_ids, members - current_ids
        counts[0][len(old)] += 1
        counts[1][len(new)] += 1
        if IDENTITY in members:
            quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            copies.update(quantity)
            affected[key] = {'copies': quantity, 'missing_before': len(old), 'missing_after': len(new)}
        if old == {IDENTITY}:
            assert not new and not admission[key]['play_accepted']
            complete.append(key)
    assert len(complete) == 14 and counts[0][0] == 277 and counts[1][0] == 291
    assert set(complete) <= set(backlog['decks']['Hogaak Tempo']['variants'])
    assert affected.keys() == set(frozen['source_list_usage'])
    paths = set(build()['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, ENGINES, WINDOWS,
                                      LAND_NAMES, row['ticket'], binding['path']}
    return {
        'base_commit': BASE, 'source_commit': git('rev-parse', 'HEAD'),
        'identity': IDENTITY, 'owner_ticket': row['ticket'], 'face': face, 'clauses': clauses,
        'oracle_source_binding': binding, 'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(paths)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_cabal_therapy': sha(after)},
        'registered_definitions': {'base': len(base), 'with_cabal_therapy': len(current)},
        'selected_identities': len(selected),
        'selected_definitions': {'base': len(base_ids), 'with_cabal_therapy': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': counts[0][0], 'with_cabal_therapy': counts[1][0]},
        'missing_definition_histograms': {'base': counts[0], 'with_cabal_therapy': counts[1]},
        'copies_by_zone': copies, 'affected_variants': affected,
        'newly_definition_complete_variant_ids': sorted(complete),
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    runs = {'rust': rust, 'forge': forge, 'xmage': xmage}
    pins = read(ENGINES)
    revisions = {}
    inspections = {}
    for engine, run in runs.items():
        assert (run / 'exit').read_text().strip() == '0'
        assert not (run / 'project-source.status').read_text()
        commit, tree = (run / 'project.revision').read_text().splitlines()
        assert tree == git('rev-parse', f'{commit}^{{tree}}')
        revisions[engine] = commit
        if engine != 'rust':
            assert read(run / 'input.json') == read(WINDOWS)
            assert (run / 'revision').read_text().strip() == pins[engine]['revision']
            assert not git('diff', '--name-only', revisions['rust'], commit, '--', WINDOWS, ENGINES)
            adapter = f'tools/cabal-therapy/{engine}/MagicAiCabalTherapyTest.java'
            assert (run / 'adapter.java').read_text().strip() == git('show', f'{commit}:{adapter}')
            inspections[engine] = sorted(f"{test.get('classname')}.{test.get('name')}"
                for report in (run / 'reports').glob('TEST-*.xml')
                for test in ElementTree.parse(report).iter('testcase')
                if not test.get('classname').endswith('MagicAiCabalTherapyTest'))
    basenames = {f"{row['name']}-{seat}.json" for row in read(WINDOWS) for seat in SEATS}
    projections = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    rows = []
    for name in sorted(basenames):
        paths = {engine: directory / name for engine, directory in projections.items()}
        values = {engine: read(path) for engine, path in paths.items()}
        delta = {engine: {key: {'rust': values['rust'].get(key), 'native': values[engine].get(key)}
                          for key in sorted(values['rust'].keys() | values[engine].keys())
                          if values['rust'].get(key) != values[engine].get(key)}
                 for engine in ('forge', 'xmage')}
        rows.append({'window': Path(name).stem, 'projections': values,
                     'sha256': {engine: sha(path) for engine, path in paths.items()}, 'differences': delta})
    return {'project_commits': revisions, 'windows_sha256': sha(ROOT / WINDOWS),
            'native_pins': {engine: pins[engine]['revision'] for engine in ('forge', 'xmage')},
            'original_test_cases': inspections,
            'matches_by_engine': {engine: sum(not row['differences'][engine] for row in rows)
                                  for engine in ('forge', 'xmage')},
            'windows': rows}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for command, paths in [('identity', ('base', 'current')), ('compare', ('rust', 'forge', 'xmage'))]:
        subcommand = commands.add_parser(command)
        for path in (*paths, 'output'):
            subcommand.add_argument(path, type=Path)
    args = parser.parse_args()
    result = (identity(args.base, args.current) if args.command == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    args.output.write_text(json.dumps(result, sort_keys=True, indent=2, ensure_ascii=False) + '\n')
