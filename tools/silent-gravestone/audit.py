"""Verify the frozen identity and compare the recorded native checkpoints."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys
from xml.etree import ElementTree

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = 'b754cd49893776225cc5ed0885d87b42a96ffdb0'
NAME = 'Silent Gravestone'
IDENTITY = '803815c5-12be-48b3-a101-f416c1ef9b7b'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/silent-gravestone/windows.json'
SCOPE = 'tools/silent-gravestone'
SEATS = ('One', 'Two')
RULE_NUMBERS = ('101.2', '107.5', '113.6', '113.7a', '115.1a', '115.1c', '115.1d',
                '115.7d', '115.10a', '117.1b', '121.1', '400.7', '601.2c', '601.2h',
                '602.2b', '608.2b', '608.2c', '608.2f', '609.3', '611.3b', '613.1f',
                '700.7', '701.13a', '702.66a', '704.5b')


def digest(data):
    return hashlib.sha256(data).hexdigest()


def compiled(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = compiled(before), compiled(after)
    assert current - old == {NAME} and old < current
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert digest(encoded(oracle)) == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and not frozen['keywords']
    exact = {entry['paragraph_id']: use['exact'] for entry in read(PARAGRAPHS)
             for use in entry['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = digest(line)

    live = build()
    card, = [row for row in live['cards'] if row['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(part['name'] for part in pool['matrix'][key]['faces'])])}

    old_ids, current_ids = selected(old), selected(current)
    assert current_ids == old_ids | {IDENTITY}
    histograms = [Counter(), Counter()]
    copies = Counter()
    affected, complete = {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_ids, members - current_ids
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY in members:
            count = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            copies.update(count)
            assert not admission[key]['play_accepted']
            affected[key] = {'copies': count, 'remaining_before': sorted(prior),
                             'remaining_after': sorted(later), 'play_accepted': False}
            if not later:
                assert prior == {IDENTITY}
                complete[key] = sorted(name for name, deck in backlog['decks'].items()
                                       if key in deck['variants'])
    assert len(complete) == 3 and [h[0] for h in histograms] == [318, 321]
    assert affected.keys() == set(frozen['source_list_usage'])
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                     owner['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'identity': IDENTITY,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': frozen['ability_review'],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_ids), 'current': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'missing_definition_histograms': {'base': histograms[0], 'current': histograms[1]},
        'new_definition_complete_variants': complete,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'qualification_granted': False,
    }


def window_names():
    return {f"{w['name']}-{seat}" for w in read(WINDOWS) for seat in SEATS}


def differences(rust, native, prefix=''):
    if isinstance(rust, dict) and isinstance(native, dict) and rust.keys() == native.keys():
        return {field: values for key in rust
                for field, values in differences(rust[key], native[key], f'{prefix}.{key}').items()}
    return {} if rust == native else {prefix.lstrip('.'): {'rust': rust, 'native': native}}


def compare(rust, forge, xmage):
    project = (rust / 'project.revision').read_bytes()
    assert not (rust / 'project-source.status').read_bytes()
    names = window_names()
    rust_states = {f.stem: read(f) for f in (rust / 'projections').glob('*.json')}
    assert rust_states.keys() == names
    result = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'project.revision').read_bytes() == project
        assert not (run / 'project-source.status').read_bytes()
        pin = read(PINS)[engine]['revision']
        assert (run / 'revision').read_text().strip() == pin
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / SCOPE / engine / 'MagicAiSilentGravestoneTest.java')
        assert not (run / 'direct-originals.log').read_bytes()
        native = {f.stem: read(f) for f in (run / 'projection').glob('*.json')}
        assert native.keys() == names
        cases = [case for report in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        adapter = [case for case in cases if case.get('classname').endswith('.MagicAiSilentGravestoneTest')]
        originals = sorted(f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in adapter)
        assert len(adapter) == len(names)
        assert all(not any(case.findall(tag) for tag in ('failure', 'error', 'skipped')) for case in cases)
        assert len(originals) == (2 if engine == 'xmage' else 0)
        delta = {name: differences(rust_states[name], native[name]) for name in sorted(names)}
        result[engine] = {
            'pin': pin,
            'authored_windows': len(names),
            'unchanged_originals_passed': originals,
            'exact_matches': [name for name, changes in delta.items() if not changes],
            'differences': {name: changes for name, changes in delta.items() if changes},
        }
        if engine == 'xmage':
            raw = {f.stem: read(f) for f in (run / 'diagnostics').glob('*.json')}
            assert raw.keys() == names
            result[engine]['unfiltered_candidate_differences'] = {
                name: delta for name, value in sorted(raw.items())
                if (delta := differences({key: rust_states[name][key] for key in value}, value))
            }
    return result


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    identity = sub.add_parser('identity')
    for argument in ('before', 'after', 'out'):
        identity.add_argument(argument, type=Path)
    comparison = sub.add_parser('compare')
    for argument in ('rust', 'forge', 'xmage', 'out'):
        comparison.add_argument(argument, type=Path)
    args = cli.parse_args()
    value = (roster(args.before, args.after) if args.task == 'identity'
             else compare(args.rust, args.forge, args.xmage))
    args.out.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')
