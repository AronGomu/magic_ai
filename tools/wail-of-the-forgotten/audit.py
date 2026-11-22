"""Bind the compiled Wail definition and compare the paired reference projections."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '5420fe083dbde388d8b73d81cbd37cf9b4b6649f'
NAME = 'Wail of the Forgotten'
IDENTITY = '030b5408-f216-43e4-8593-f78d22821876'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/wail-of-the-forgotten/windows.json'
SCOPE = 'tools/wail-of-the-forgotten'
SEATS = ('One', 'Two')


def compiled(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def rules_bindings():
    source = (ROOT / RULES).read_bytes()
    result = {}
    for rule in ('101.3', '110.4a', '115.8', '117.1a', '121.5', '400.3', '400.7',
                 '404.3', '601.2b', '601.2c', '601.2g', '608.2b', '608.2c',
                 '608.2d', '700.2a', '700.2d', '700.2g', '700.11', '701.9a',
                 '701.9b', '701.17a', '707.10', '707.10c'):
        line, = re.findall(rb'^' + re.escape(rule.encode()) + rb'\.? [^\r\n]*', source, re.MULTILINE)
        result[rule] = sha256(line).hexdigest()
    return result


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not row['semantic_references']
    assert frozen['keywords'] == ['Descend']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    owner_ticket = (ROOT / row['ticket']).read_text()
    assert binding['object_sha256'] in owner_ticket and IDENTITY in owner_ticket
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts')
    exact = {entry['paragraph_id']: use['exact'] for entry in read(PARAGRAPHS)
             for use in entry['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']

    old, current = compiled(before), compiled(after)
    assert len(old) == 187 and len(current) == 188 and current == old | {NAME}
    live = build()
    registered = sorted(card['name'] for card in live['cards'] if card['definition_registered'])
    card, = [card for card in live['cards'] if card['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert current - set(registered) == {'Veil of Summer', 'Rough', 'Tumble'}
    assert set(registered) <= current

    selected = set(pool['selected_card_ids'])

    def membership(names):
        return {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    old_ids, current_ids = membership(old), membership(current)
    assert len(selected) == 745 and current_ids - old_ids == {IDENTITY}
    histograms = [Counter(), Counter()]
    copies = Counter()
    affected = {}
    completed = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        missing_before, missing_after = members - old_ids, members - current_ids
        histograms[0][len(missing_before)] += 1
        histograms[1][len(missing_after)] += 1
        if IDENTITY in members:
            quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            copies.update(quantity)
            affected[key] = {
                'copies': quantity,
                'missing_before': len(missing_before),
                'missing_after': len(missing_after),
            }
            assert not admission[key]['play_accepted']
            if not missing_after:
                assert missing_before == {IDENTITY}
                completed[key] = sorted(name for name, deck in backlog['decks'].items()
                                        if key in deck['variants'])

    assert len(pool['variants']) == 1595 and len(completed) == 5
    assert (histograms[0][0], histograms[1][0]) == (277, 282)
    assert affected.keys() == set(frozen['source_list_usage'])
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                     row['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'identity': IDENTITY,
        'owner_ticket': row['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': frozen['ability_review'],
        'rules_paragraphs_sha256': rules_bindings(),
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'live_source_catalogue_sha256': sha256(json.dumps(registered, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest(),
        'selected_identities': len(selected),
        'selected_definitions': {'base': len(old_ids), 'current': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'missing_definition_histograms': {'base': histograms[0], 'current': histograms[1]},
        'new_definition_complete_variants': completed,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'qualification_granted': False,
    }


def differences(rust, native, prefix=''):
    if isinstance(rust, dict) and isinstance(native, dict) and rust.keys() == native.keys():
        return {field: delta for key in rust
                for field, delta in differences(rust[key], native[key], f'{prefix}.{key}').items()}
    return {} if rust == native else {prefix.lstrip('.'): {'rust': rust, 'native': native}}


def revision(directory):
    assert (directory / 'exit').read_text().strip() == '0'
    assert not (directory / 'project-source.status').read_text()
    commit, tree = (directory / 'project.revision').read_text().splitlines()
    assert tree == subprocess.check_output(['git', 'rev-parse', f'{commit}^{{tree}}'],
                                           cwd=ROOT, text=True).strip()
    return commit


def suite(path, count):
    tests = ET.parse(path).getroot().attrib
    assert int(tests['tests']) == count
    assert all(int(tests.get(key, 0)) == 0 for key in ('errors', 'failures', 'skipped'))
    return count


def comparison(rust, forge, xmage):
    directories = {'rust': rust, 'forge': forge, 'xmage': xmage}
    revisions = {key: revision(directory) for key, directory in directories.items()}
    pins = read(PINS)
    names = {f"{row['name']}-{seat}.json" for row in read(WINDOWS) for seat in SEATS}
    projected = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    for engine in ('forge', 'xmage'):
        directory = directories[engine]
        assert read(directory / 'input.json') == read(WINDOWS)
        assert (directory / 'revision').read_text().strip() == pins[engine]['revision']
        assert not (directory / 'originals.log').read_text()
        suite(directory / 'adapter.xml', len(names))
        assert {path.name for path in projected[engine].glob('*.json')} == names
        subprocess.run(['git', 'diff', '--exit-code', revisions['rust'], revisions[engine], '--',
                        WINDOWS, PINS, f'{SCOPE}/run-native.sh', f'{SCOPE}/{engine}'],
                       cwd=ROOT, check=True)
    suite(xmage / 'original.xml', 3)
    assert {path.name for path in projected['rust'].glob('*.json')} == names
    rows = []
    for name in sorted(names):
        paths = {engine: directory / name for engine, directory in projected.items()}
        values = {engine: read(path) for engine, path in paths.items()}
        rows.append({
            'window': Path(name).stem,
            'sha256': {engine: sha(path) for engine, path in paths.items()},
            'differences': {engine: differences(values['rust'], values[engine]) for engine in ('forge', 'xmage')},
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
    for name, paths in [('identity', ('before', 'after')), ('compare', ('rust', 'forge', 'xmage'))]:
        command = commands.add_parser(name)
        for path in (*paths, 'output'):
            command.add_argument(path, type=Path)
    args = parser.parse_args()
    result = (identity(args.before, args.after) if args.command == 'identity'
              else comparison(args.rust, args.forge, args.xmage))
    args.output.write_text(json.dumps(result, sort_keys=True, indent=2, ensure_ascii=False) + '\n')
