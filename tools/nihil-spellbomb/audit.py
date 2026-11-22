"""Verify the frozen identity, roster delta, and paired native checkpoints."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'fdd69a93741854bf850453588209ac54ac260af3'
SPELLBOMB = 'b713e49f-1b13-42d1-91f2-cc7a579e7614'
SNUFF_OUT = '324824cb-f938-401c-b9b5-d8908b431ef0'
NAME = 'Nihil Spellbomb'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
ENGINES = 'data/reference-engines.json'
WINDOWS = 'fixtures/nihil-spellbomb/windows.json'
RULE_NUMBERS = (
    '113.7a', '113.8', '115.4', '117.1b', '117.5', '118.12', '121.3', '202.2', '202.3',
    '400.3', '400.7', '601.2c', '601.2h', '602.2b', '603.3a', '603.3b', '603.6c',
    '603.10a', '605.3a', '608.2b', '608.2d', '608.2g', '614.1a', '614.6',
    '701.21a', '702.11b', '704.5b',
)


def identity(catalogue):
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][SPELLBOMB]
    owner = backlog['identities'][SPELLBOMB]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == SPELLBOMB and binding['uri'].endswith('/' + card['id']))
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert frozen['oracle_object_hash'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clauses = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face
    assert sorted(clause['oracle_text'] for clause in clauses) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    paragraphs = {}
    for number in RULE_NUMBERS:
        paragraph, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        paragraphs[number] = hash_bytes(paragraph)

    compiled = json.loads(catalogue.read_bytes())
    assert compiled == sorted(set(compiled)) and NAME in compiled and 'Snuff Out' not in compiled
    live = build()
    source_names = {row['name']: row['oracle_id'] for row in live['cards'] if row['definition_registered']}
    assert source_names[NAME] == SPELLBOMB and 'Snuff Out' not in source_names
    selected = set(pool['selected_card_ids'])
    names = set(compiled)
    present = {
        card for card in selected
        if names.intersection([pool['matrix'][card]['name'], *(f['name'] for f in pool['matrix'][card]['faces'])])
    }
    base = present - {SPELLBOMB}
    stages = {
        'base': base,
        'spellbomb': present,
        'snuff_out_only_projected': base | {SNUFF_OUT},
        'both_projected': present | {SNUFF_OUT},
    }
    gaps = {stage: Counter() for stage in stages}
    usage, complete, joint = {}, {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = set(variant['main']) | set(variant['sideboard'])
        missing = {stage: members - available for stage, available in stages.items()}
        for stage, omitted in missing.items():
            gaps[stage][len(omitted)] += 1
        if SPELLBOMB in members:
            usage[key] = {zone: variant[zone].get(SPELLBOMB, 0) for zone in ('main', 'sideboard')}
        if missing['base'] in ({SPELLBOMB}, {SPELLBOMB, SNUFF_OUT}):
            row = {
                'archetypes': [name for name, deck in backlog['decks'].items() if key in deck['variants']],
                'copy_counts': {
                    card: {zone: variant[zone].get(card, 0) for zone in ('main', 'sideboard')}
                    for card in sorted(missing['base'])
                },
                'missing_definitions': {stage: sorted(omitted) for stage, omitted in missing.items()},
                'play_accepted': admission[key]['play_accepted'],
            }
            assert not row['play_accepted']
            (complete if missing['base'] == {SPELLBOMB} else joint)[key] = row
    assert set(usage) == set(frozen['source_list_usage'])
    assert len(complete) == gaps['spellbomb'][0] - gaps['base'][0] == 4
    assert len(joint) == gaps['both_projected'][0] - gaps['snuff_out_only_projected'][0] - len(complete) == 24
    inputs = set(live['inputs']) | {POOL, ADMISSION, BACKLOG, RULES, owner['ticket'], WINDOWS,
                                   backlog['identities'][SNUFF_OUT]['ticket'], binding['path'], ENGINES}
    return {
        'base_commit': BASE,
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'identity': SPELLBOMB,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': [{key: clause[key] for key in ('face', 'ability_kind', 'paragraph_id', 'oracle_text')}
                    for clause in clauses],
        'rules_paragraphs_sha256': paragraphs,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'catalogue_sha256': sha(catalogue),
        'compiled_turn_definitions': [len(compiled) - 1, len(compiled)],
        'compiled_names_missing_from_source_scanner': sorted(names - source_names.keys()),
        'selected_identities': len(selected),
        'selected_definitions': {stage: len(available) for stage, available in stages.items()},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {stage: counts[0] for stage, counts in gaps.items()},
        'variant_counts_by_missing_identities': gaps,
        'copies_by_zone': {zone: sum(row[zone] for row in usage.values()) for zone in ('main', 'sideboard')},
        'affected_variants': len(usage),
        'variants_completed_by_spellbomb': complete,
        'variants_waiting_only_for_snuff_out': joint,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    pins = read(ENGINES)
    engines = {'forge': forge, 'xmage': xmage}
    windows = read(WINDOWS)
    names = {f'{row["name"]}-{seat}' for row in windows for seat in ('One', 'Two')}
    directories = {'rust': rust}
    for name, directory in engines.items():
        assert (directory / 'revision').read_text().strip() == pins[name]['revision']
        assert (directory / 'exit').read_text().strip() == '0'
        assert (directory / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        directories[name] = directory / 'projection'
    for directory in directories.values():
        assert {path.stem for path in directory.glob('*.json')} == names
    comparisons = {}
    for name in sorted(names):
        inputs = {engine: directory / f'{name}.json' for engine, directory in directories.items()}
        projections = {engine: json.loads(path.read_bytes()) for engine, path in inputs.items()}
        for engine in engines:
            assert projections[engine] == projections['rust'], (name, engine, projections)
        comparisons[name] = {
            'checkpoints': projections['rust'],
            'raw_sha256': {engine: sha(path) for engine, path in inputs.items()},
        }
    return {
        'fixture_sha256': sha(ROOT / WINDOWS),
        'reference_revisions': {name: pins[name]['revision'] for name in engines},
        'paired_windows': len(names),
        'native_comparisons_matched': len(names) * len(engines),
        'comparisons': comparisons,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest='mode', required=True)
    roster = modes.add_parser('identity')
    roster.add_argument('catalogue', type=Path)
    roster.add_argument('output', type=Path)
    paired = modes.add_parser('compare')
    for argument in ('rust', 'forge', 'xmage', 'output'):
        paired.add_argument(argument, type=Path)
    args = parser.parse_args()
    result = (identity(args.catalogue) if args.mode == 'identity'
              else compare(args.rust, args.forge, args.xmage))
    with args.output.open('x') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2, sort_keys=True)
        stream.write('\n')
