"""Bind the frozen Harbinger identity and compare pinned native projections."""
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

BASE = '89295ce5e610114a5f743d8bf9ead7d293bf9f66'
CARD = 'Harbinger of the Seas'
IDENTITY = '84910453-e5dc-4bff-8554-86a5f4ab2746'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/harbinger-of-the-seas/windows.json'
SEATS = ('One', 'Two')
RULE_NUMBERS = (
    '202.2', '202.3', '205.3i', '302.1', '305.6', '305.7', '400.7',
    '601.2f', '601.2g', '601.2h', '604.2', '608.3', '611.3a',
    '611.3b', '613.1d', '613.7', '613.7a', '613.7d', '613.8a',
    '614.12', '704.5g',
)


def compiled_names(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names))
    return set(names)


def identity(before, after):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    row = backlog['identities'][IDENTITY]
    assert frozen == row['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not row['semantic_references']
    assert not frozen['keywords'] and not frozen['deck_limit_exception']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert not oracle.get('all_parts') and frozen['oracle_object_hash'] in (ROOT / row['ticket']).read_text()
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

    catalogues = {'base': compiled_names(before), 'with_harbinger': compiled_names(after)}
    assert [len(names) for names in catalogues.values()] == [182, 183]
    assert catalogues['with_harbinger'] - catalogues['base'] == {CARD}
    assert catalogues['base'] < catalogues['with_harbinger']
    live = build()
    literal = {card['name']: card['oracle_id'] for card in live['cards'] if card['definition_registered']}
    assert literal[CARD] == IDENTITY and len(literal) == 180
    compiled_only = catalogues['with_harbinger'] - literal.keys()
    assert compiled_only == {'Rough', 'Tumble', 'Veil of Summer'}
    assert literal.keys() <= catalogues['with_harbinger']
    literal_digest = sha256(json.dumps(sorted(literal), separators=(',', ':'), ensure_ascii=False).encode())

    selected = set(pool['selected_card_ids'])
    matched = {
        stage: {key for key in selected if names.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}
        for stage, names in catalogues.items()
    }
    assert [len(ids) for ids in matched.values()] == [136, 137]
    assert matched['with_harbinger'] - matched['base'] == {IDENTITY}
    assert matched['with_harbinger'] > matched['base']
    selected_literal = selected.intersection(literal.values())
    assert matched['with_harbinger'] - selected_literal == {pool['name_resolution']['veil of summer']}

    counts = {stage: Counter() for stage in matched}
    affected = {}
    completed = {}
    copies = Counter()
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        gaps = {stage: members - definitions for stage, definitions in matched.items()}
        for stage, remaining in gaps.items():
            counts[stage][len(remaining)] += 1
        assert bool(gaps['with_harbinger']) == bool(members - selected_literal)
        if IDENTITY not in members:
            continue
        quantity = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(quantity)
        assert not admission[key]['play_accepted']
        affected[key] = {
            'copies': quantity,
            'missing_definition_counts': {stage: len(ids) for stage, ids in gaps.items()},
            'play_accepted': admission[key]['play_accepted'],
        }
        if gaps['base'] == {IDENTITY}:
            decks = [name for name, deck in backlog['decks'].items() if key in deck['variants']]
            assert decks == ['Dimir Tempo'] and quantity == {'main': 0, 'sideboard': 1}
            completed[key] = {'archetype': decks[0], **affected[key]}

    assert affected.keys() == set(frozen['source_list_usage'])
    assert len(pool['variants']) == 1595 and len(selected) == 745
    assert [counts[stage][0] for stage in matched] == [200, 202]
    assert len(completed) == 2 and len(affected) == 17 and copies == {'main': 7, 'sideboard': 19}
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, row['ticket'], binding['path'], ENGINES, WINDOWS}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'identity': IDENTITY,
        'owner_ticket': row['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': {key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')},
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'with_harbinger': sha(after)},
        'turn_definitions': {stage: len(names) for stage, names in catalogues.items()},
        'literal_source_scanner': {
            'before': len(literal) - 1, 'after': len(literal),
            'membership_sha256': literal_digest.hexdigest(),
            'compiled_names_missed': sorted(compiled_only),
        },
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(ids) for stage, ids in matched.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: gaps[0] for stage, gaps in counts.items()},
        'variant_counts_by_missing_identities': counts,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'variants_completed_by_harbinger': completed,
        'qualification_granted': False,
    }


def differences(rust, native, path=''):
    if isinstance(rust, dict) and isinstance(native, dict):
        assert rust.keys() == native.keys(), path
        return {key: delta for field in rust
                for key, delta in differences(rust[field], native[field], f'{path}.{field}').items()}
    if isinstance(rust, list) and isinstance(native, list) and len(rust) == len(native):
        return {key: delta for i, (expected, actual) in enumerate(zip(rust, native))
                for key, delta in differences(expected, actual, f'{path}[{i}]').items()}
    return {} if rust == native else {path.lstrip('.'): {'rust': rust, 'native': native}}


def xmage_entry_difference(window):
    # The pinned engine offers Steam Vents' replacement under either setter.
    # Declining leaves the entrant tapped through the rest of the first turn.
    mana = {CARD: ['Blue'], 'Blood Moon': ['Red']}
    prior_choices = [['Blue', 'Red'], *(mana[name] for name in window['sources'][:-1])]
    return {
        'first_entry.life_offer': {'rust': None, 'native': 2},
        'first_entry.tapped': {'rust': False, 'native': True},
        'first_entry.mana_choices': {'rust': mana[window['sources'][-1]], 'native': []},
        **{f'removals[{index}].entrant_mana_choices': {'rust': choices, 'native': []}
           for index, choices in enumerate(reversed(prior_choices))},
    }


def project_commit(directory):
    assert (directory / 'project-source.status').read_text() == ''
    commit, tree = (directory / 'project.revision').read_text().splitlines()
    recorded_tree = subprocess.check_output(
        ['git', 'rev-parse', f'{commit}^{{tree}}'], cwd=ROOT, text=True,
    ).strip()
    assert recorded_tree == tree
    return commit


def compare(rust, forge, xmage):
    windows = read(WINDOWS)
    names = {f"{row['name']}-{seat}" for row in windows for seat in SEATS}
    pins = read(ENGINES)
    roots = {'rust': rust / 'projections', 'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    revisions = {}
    source_commits = {}
    assert (rust / 'exit').read_text().strip() == '0'
    source_commits['rust'] = project_commit(rust)
    for engine, directory in [('forge', forge), ('xmage', xmage)]:
        revision = (directory / 'revision').read_text().strip()
        assert revision == pins[engine]['revision']
        assert (directory / 'exit').read_text().strip() == '0'
        assert (directory / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        source_commits[engine] = project_commit(directory)
        # A Rust-only fix can reuse a pristine native run with identical inputs.
        scope = 'tools/harbinger-of-the-seas'
        subprocess.run(
            ['git', 'diff', '--quiet', source_commits[engine], source_commits['rust'], '--',
             WINDOWS, ENGINES, f'{scope}/run-native.sh', f'{scope}/{engine}'],
            cwd=ROOT, check=True,
        )
        revisions[engine] = revision
    for directory in roots.values():
        assert {file.stem for file in directory.glob('*.json')} == names

    cases = {}
    matches = dict.fromkeys(revisions, 0)
    for window in windows:
        mirrored = []
        for seat in SEATS:
            name = f"{window['name']}-{seat}"
            paths = {engine: directory / f'{name}.json' for engine, directory in roots.items()}
            traces = {engine: json.loads(path.read_bytes()) for engine, path in paths.items()}
            assert set(traces['rust']) == {'before', 'casts', 'first_entry', 'removals', 'restored_entry'}
            delta = {engine: differences(traces['rust'], traces[engine]) for engine in revisions}
            assert not delta['forge'], (name, delta['forge'])
            assert delta['xmage'] == xmage_entry_difference(window), (name, delta['xmage'])
            for engine in revisions:
                matches[engine] += not delta[engine]
            cases[name] = {
                'rust_checkpoints': traces['rust'],
                'differences': delta,
                'projection_sha256': {engine: sha(path) for engine, path in paths.items()},
            }
            mirrored.append(traces)
        assert mirrored[0] == mirrored[1], window['name']
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'project_source_commits': source_commits,
        'reference_revisions': revisions,
        'windows_with_seats': len(names),
        'exact_matches': matches,
        'cases': cases,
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
