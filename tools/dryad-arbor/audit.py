"""Verify the frozen identity, native projections, and stock replay readers."""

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

BASE = 'dcc083ca2eb9b8a0380c389406aab8886632aa10'
CARD = 'Dryad Arbor'
IDENTITY = 'e996cd67-739c-40f4-b276-0042acf26c71'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
FIXTURE = 'fixtures/dryad-arbor/windows.json'
SEATS = ('One', 'Two')
WINDOWS = {f'{name}-{seat}' for name in ('play', 'fetch', 'layers') for seat in SEATS}
RULE_NUMBERS = ('202.3a', '204.2', '205.3c', '205.4c', '302.6', '305.1', '305.2',
                '305.4', '305.6', '305.7', '305.9', '400.7', '508.1a', '509.1a',
                '510.2', '605.3b', '613.1d', '613.7', '704.5g')


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def identity(before_path, after_path):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    face, = frozen['faces']
    clause, = frozen['ability_review']
    assert frozen == row['frozen_matrix'] and frozen['deck_selected'] and face['name'] == CARD
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['keywords'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert not oracle.get('all_parts') and frozen['oracle_object_hash'] in (ROOT / row['ticket']).read_text()
    assert {key: oracle[key] for key in face} == face
    assert clause['face'] == 0 and clause['oracle_text'] == face['oracle_text']
    assert face['color_indicator'] == ['G'] and face['mana_cost'] == ''
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rule_text = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rule_text, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    catalogues = {'base': catalogue(before_path), 'with_dryad_arbor': catalogue(after_path)}
    assert [len(names) for names in catalogues.values()] == [184, 185]
    assert catalogues['base'] < catalogues['with_dryad_arbor']
    assert catalogues['with_dryad_arbor'] - catalogues['base'] == {CARD}
    live = build()
    literal = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert len(literal) == 182 and literal[CARD] == IDENTITY
    assert catalogues['with_dryad_arbor'] - literal.keys() == {'Rough', 'Tumble', 'Veil of Summer'}
    assert literal.keys() <= catalogues['with_dryad_arbor']
    selected = set(pool['selected_card_ids'])
    assert len(selected) == 745 and len(pool['variants']) == 1595
    matched = {
        stage: {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}
        for stage, names in catalogues.items()
    }
    assert matched['with_dryad_arbor'] > matched['base']
    assert matched['with_dryad_arbor'] - matched['base'] == {IDENTITY}
    assert [len(ids) for ids in matched.values()] == [138, 139]
    assert matched['with_dryad_arbor'] - selected.intersection(literal.values()) == {
        pool['name_resolution']['veil of summer']
    }

    shared_names = {CARD, 'Dark Matter Manipulator', 'Hogaak, Arisen Necropolis'}
    shared = {key for key in selected if pool['matrix'][key]['name'] in shared_names}
    assert len(shared) == 3
    missing_counts = {stage: Counter() for stage in matched}
    copies = Counter()
    appearances = set()
    jointly_completed = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - available for stage, available in matched.items()}
        for stage, remaining in gaps.items():
            missing_counts[stage][len(remaining)] += 1
        if IDENTITY not in members:
            continue
        appearances.add(key)
        quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(quantity)
        assert not admission[key]['play_accepted']
        if gaps['base'] == shared:
            archetypes = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
            assert archetypes == ['Hogaak Tempo']
            jointly_completed[key] = {'copies': quantity, 'play_accepted': admission[key]['play_accepted']}

    assert appearances == set(frozen['source_list_usage'])
    assert len(appearances) == 195 and copies == {'main': 258, 'sideboard': 0}
    assert [counts[0] for counts in missing_counts.values()] == [205, 205]
    assert len(jointly_completed) == 71
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, row['ticket'], binding['path'],
                                   ENGINES, FIXTURE}
    return {
        'base_commit': BASE,
        'implementation_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'],
                                                         cwd=ROOT, text=True).strip(),
        'oracle_identity': IDENTITY,
        'oracle_source_binding': binding,
        'frozen_face': face,
        'frozen_clause': clause,
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before_path), 'with_dryad_arbor': sha(after_path)},
        'turn_definitions': {stage: len(names) for stage, names in catalogues.items()},
        'selected_identities_defined': {stage: len(ids) for stage, ids in matched.items()},
        'literal_selected_identities_defined': len(selected.intersection(literal.values())),
        'compiled_only_selected_identity': 'Veil of Summer',
        'variants_by_missing_definition_count': missing_counts,
        'arbor_appearances': len(appearances),
        'arbor_copies': copies,
        'three_card_shared_gaps': sorted(shared_names),
        'hogaak_tempo_variants_with_exactly_those_gaps': jointly_completed,
    }


def projections(directory):
    paths = {path.stem: path for path in (directory / 'projections').glob('*.json')}
    assert set(paths) == WINDOWS, paths.keys()
    return {name: json.loads(path.read_bytes()) for name, path in paths.items()}


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    values = {engine: projections(directory) for engine, directory in
              (('rust', rust), ('forge', forge), ('xmage', xmage))}
    native = {}
    for engine, directory in (('forge', forge), ('xmage', xmage)):
        assert (directory / 'exit').read_text().strip() == '0'
        assert (directory / 'input.json').read_bytes() == (ROOT / FIXTURE).read_bytes()
        assert (directory / 'revision').read_text().strip() == pins[engine]['revision']
        adapter_name = 'MagicAiDryadArborTest'
        adapter = ROOT / f'tools/dryad-arbor/{engine}/{adapter_name}.java'
        assert sha(adapter) == sha(directory / 'adapter.java')
        assert (directory / 'classes.sha256').stat().st_size > 0
        originals = []
        authored = []
        for report in (directory / 'reports').glob('TEST-*.xml'):
            for case in ElementTree.parse(report).iter('testcase'):
                name = f"{case.get('classname')}#{case.get('name')}"
                assert case.find('failure') is None and case.find('error') is None, name
                item = {'case': name, 'skipped': case.find('skipped') is not None}
                (authored if case.get('classname').endswith('.' + adapter_name) else originals).append(item)
        assert len(authored) == len(WINDOWS) and not any(case['skipped'] for case in authored)
        assert originals
        native[engine] = {
            'revision': pins[engine]['revision'],
            'adapter_sha256': sha(adapter),
            'authored': sorted(authored, key=lambda case: case['case']),
            'originals': sorted(originals, key=lambda case: case['case']),
            'original_search_sha256': sha(directory / 'originals.log'),
        }

    windows = {}
    for name in sorted(WINDOWS):
        expected = values['rust'][name]
        differences = {}
        for engine in native:
            actual = values[engine][name]
            differences[engine] = {
                key: {'rust': expected.get(key), engine: actual.get(key)}
                for key in sorted(expected.keys() | actual.keys())
                if key not in expected or key not in actual or expected[key] != actual[key]
            }
        windows[name] = {
            'rust': expected,
            'differences': differences,
            'matches': {engine: not delta for engine, delta in differences.items()},
        }
    return {'fixture_sha256': sha(ROOT / FIXTURE), 'native': native, 'windows': windows}


def replay_check(run, binaries):
    def invoke(binary, *args):
        return subprocess.run([binaries / binary, *map(str, args)], capture_output=True)

    def checked(binary, *args):
        result = invoke(binary, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    paths = sorted((run / 'recordings').glob('*.json'))
    assert {p.stem.removesuffix('-human-play') for p in paths} == WINDOWS
    out = run / 'readers'
    out.mkdir()
    checkpoints_total = 0
    frames = 0
    records = {}
    for path in paths:
        assert b'Rules replay verified' in checked('mtg-runner', 'rules-verify', path)
        recording = json.loads(path.read_bytes())
        checkpoints = recording['checkpoints']
        checkpoints_total += len(checkpoints)
        indices = [0, len(checkpoints) // 2, len(checkpoints) - 1]
        for index in indices:
            for number, seat in enumerate(SEATS):
                raw = checked('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoints[index]['observations'][number], checkpoints[index]['observations'][1 - number]
                assert frame['observation'] == own
                assert all(str(card['id']) not in own['characteristics'] for card in other['state']['own_hand'])
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                frames += 1
        raw = checked('mtg-desktop', path, '--frame', indices[-1], '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        records[path.name] = {
            'sha256': sha(path),
            'checkpoints': len(checkpoints),
            'desktop_frame_indices': indices,
            'engine_source_hash': recording['engine_source_hash'],
            'content_hash': recording['content_hash'],
        }

    sample = run / 'recordings' / 'play-One-human-play.json'
    wrong_mana = json.loads(sample.read_bytes())
    tap, = (row['action']['TapLand'] for row in wrong_mana['case']['decisions']
            if isinstance(row['action'], dict) and 'TapLand' in row['action'])
    assert tap['mana'] == 'Green'
    tap['mana'] = 'Red'
    wrong_observation = json.loads(sample.read_bytes())
    wrong_observation['checkpoints'][-1]['observations'][1]['state']['life'][0] += 1
    rejected = {}
    for name, record in [('wrong-mana', wrong_mana), ('wrong-second-seat-observation', wrong_observation)]:
        path = out / f'{name}.json'
        write(path, record)
        rejected[name] = {}
        for binary, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = invoke(binary, *args)
            assert result.returncode != 0 and not result.stdout
            log = out / f'{name}-{binary}.log'
            log.write_bytes(result.stderr)
            rejected[name][binary] = result.returncode
    return {'recordings': records, 'runner_checkpoints': checkpoints_total,
            'desktop_player_frames': frames, 'desktop_inspection_frames': len(paths),
            'tampered_payloads_rejected_by_both_readers': rejected}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    for name, arguments in (
        ('identity', ('before', 'after')),
        ('compare', ('rust', 'forge', 'xmage')),
        ('replays', ('run', 'binaries')),
    ):
        command = commands.add_parser(name)
        for argument in (*arguments, 'output'):
            command.add_argument(argument, type=Path)
    args = parser.parse_args()
    if args.command == 'identity':
        result = identity(args.before, args.after)
    elif args.command == 'compare':
        result = compare(args.rust, args.forge, args.xmage)
    else:
        result = replay_check(args.run, args.binaries.resolve())
    write(args.output, result)
