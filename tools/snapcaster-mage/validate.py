"""Validate the frozen identity delta, native checkpoints, and strict replays."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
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

BASE = '3c773af7512392436f969fd44ef090dfe55ec88b'
NAME = 'Snapcaster Mage'
IDENTITY = '2bb2eda7-3b38-4c56-870f-c3218a1056f5'
STRIX = '37688720-03de-4eca-a82d-a0afe8d58adc'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
PINS = 'data/reference-engines.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/snapcaster-mage/windows.json'
RULE_NUMBERS = (
    '101.2', '117.1a', '118.6', '118.9d', '400.7g', '514.2', '601.2b',
    '601.2c', '601.2f', '603.3d', '603.6a', '608.2b', '611.2c',
    '616.1e', '702.8a', '702.34a', '709.3a', '712.6a', '716.2',
)
SEATS = ('One', 'Two')
ZONES = ('main', 'sideboard')
EXTRA_REPLAYS = (
    'rust-bot-source-removed', 'rust-no-alternative-stacking',
    'rust-split-flashback', 'rust-x-flashback', 'rust-therapy-mana',
    'rust-therapy-sacrifice', 'rust-hybrid-flashback', 'rust-kicked-flashback',
)
COMPANION_REPLAY = 'rust-missing-mana-cost'


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def names_for(row):
    return [row['name'], *(face['name'] for face in row['faces'])]


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    assert 'Baleful Strix' not in current
    pool, backlog, admission = map(read, (POOL, BACKLOG, ADMISSION))
    frozen, owner = pool['matrix'][IDENTITY], backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not frozen['deck_limit_exception']
    assert not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    ticket = (ROOT / owner['ticket']).read_text()
    assert IDENTITY in ticket and frozen['oracle_object_hash'] in ticket
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and face['keywords'] == ['Flash']
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    assert all(paragraph in ticket for paragraph in exact)

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    live = build()
    registered = {card['name'] for card in live['cards'] if card['definition_registered']}
    card, = [card for card in live['cards'] if card['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert current - registered == {'Veil of Summer', 'Rough', 'Tumble'} and registered <= current

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(names_for(pool['matrix'][key]))}

    old_selected, new_selected = selected(old), selected(current)
    assert new_selected == old_selected | {IDENTITY}
    variants = pool['variants']
    assert len(variants) == 1595 and len(pool['selected_card_ids']) == 745
    labels = ('base', 'current', 'with_separately_assigned_baleful_strix')
    histograms = {label: Counter() for label in labels}
    affected = {}
    for key, variant in variants.items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        missing = (members - old_selected, members - new_selected, members - new_selected - {STRIX})
        for label, gaps in zip(labels, missing):
            histograms[label][len(gaps)] += 1
        if IDENTITY in members:
            assert not admission[key]['play_accepted']
            affected[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ZONES},
                'missing': {label: sorted(gaps) for label, gaps in zip(labels, missing)},
                'production_play_accepted': False,
            }
    assert set(affected) == set(frozen['source_list_usage'])
    complete = [key for key, row in affected.items() if not row['missing']['current']]
    joint = [key for key, row in affected.items() if row['missing']['current'] == [STRIX]]
    assert len(affected) == 21 and len(complete) == len(joint) == 1
    assert histograms['current'][0] == histograms['base'][0] + 1
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                  owner['ticket'], backlog['identities'][STRIX]['ticket'], binding['path']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_definitions': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_selected), 'current': len(new_selected)},
        'frozen_variants': len(variants),
        'missing_definition_histograms': histograms,
        'definition_complete_variants': {label: h[0] for label, h in histograms.items()},
        'affected_variants': affected,
        'new_definition_complete_variants': complete,
        'variants_joint_with_baleful_strix': joint,
        'qualification_granted': False,
    }


def development(run, binary):
    pool = read(POOL)
    names = catalogue(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    def stock_name(identity):
        return next(name for name in names_for(pool['matrix'][identity]) if name in names)

    key, = read(run / 'identity-a01.json')['new_definition_complete_variants']
    variant = pool['variants'][key]
    deck = {zone: {stock_name(card): count for card, count in variant[zone].items()} for zone in ZONES}
    assert all(len(deck[zone]) == len(variant[zone]) for zone in ZONES)
    assert [sum(deck[zone].values()) for zone in ZONES] == [60, 15]
    config['setup']['decks'] = [deck, deck]
    fixture = run / 'development-fixture.json'
    write(fixture, config)
    result = subprocess.run([binary.resolve(), '--check-development', fixture], capture_output=True, text=True)
    fixture.with_suffix('.stdout').write_text(result.stdout)
    fixture.with_suffix('.stderr').write_text(result.stderr)
    assert result.returncode == 0, result.stderr
    assert f'worker was reaped (fixture SHA-256 {sha(fixture)})' in result.stdout
    return {'variant': key, 'fixture_sha256': sha(fixture), 'validated_deck_slots': 2,
            'production_play_accepted': False}


def expected_names(extra=()):
    return {f'{name}-{seat}' for name in [row['name'] for row in read(WINDOWS)] + list(extra) for seat in SEATS}


def replays(run, binary_dir):
    cli = run / 'cli'
    cli.mkdir()

    def invoke(program, *args, valid=True):
        result = subprocess.run([binary_dir.resolve() / program, *map(str, args)], capture_output=True)
        assert (result.returncode == 0) == valid, result.stderr.decode()
        if not valid:
            assert not result.stdout
        return result

    def check_recording(path):
        assert b'Rules replay verified' in invoke('mtg-runner', 'rules-verify', path).stdout
        recording = read(path)
        hashes = []
        decisions = recording['case']['decisions']
        for index, checkpoint in enumerate(recording['checkpoints']):
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                output = json.loads(raw)
                assert output['verified'] and output['inspection'] is None
                frame = output['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for key, decision_index in [('previous_decision', index - 1), ('next_decision', index)]:
                    if 0 <= decision_index < len(decisions):
                        decision = decisions[decision_index]
                        assert frame[key]['actor'] == decision['actor']
                        assert frame[key]['action'] == (decision['action'] if decision['actor'] == seat else None)
                    else:
                        assert frame[key] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics'] and str(card['id']) not in own.get('mana_values', {})
                    assert card['id'] not in own.get('mana_flashback', [])
                assert b'"random_outcomes"' not in raw and b'"libraries"' not in raw
                hashes.append(sha256(raw).hexdigest())
        raw = invoke('mtg-desktop', path, '--frame', len(recording['checkpoints']) - 1, '--inspect').stdout
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == recording['checkpoints'][-1]
        return path.stem, hashes

    recordings = {path.stem: path for path in (run / 'recordings').glob('*.json')}
    assert recordings.keys() == expected_names((*EXTRA_REPLAYS, COMPANION_REPLAY))
    companion = {f'{COMPANION_REPLAY}-{seat}': recordings.pop(f'{COMPANION_REPLAY}-{seat}') for seat in SEATS}
    cases = sorted(recordings.values())
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)
    rejected = []
    for seat_index, seat in enumerate(SEATS):
        path = run / f'recordings/countered-flashback-{seat}.json'
        illegal, leak = read(path), read(path)
        index, = [i for i, entry in enumerate(illegal['case']['decisions']) if 'ChooseTriggerTarget' in entry['action']]
        choice = illegal['case']['decisions'][index]['action']['ChooseTriggerTarget']
        private = leak['checkpoints'][index]['observations'][seat_index]['state']['own_hand'][0]
        choice['target'] = {'Object': private['id']}
        leak['checkpoints'][index]['observations'][1 - seat_index]['state']['own_hand'].append(private)
        for label, record in [(f'illegal-trigger-target-{seat}', illegal), (f'leaked-opponent-hand-{seat}', leak)]:
            bad = cli / f'{label}.json'
            write(bad, record)
            for program, args in [('mtg-runner', ('rules-verify', bad)), ('mtg-desktop', (bad,))]:
                result = invoke(program, *args, valid=False)
                (cli / f'{label}-{program}.log').write_bytes(result.stderr)
            rejected.append(label)
    sample = read(cases[0])
    for path in companion.values():
        assert read(path)['content_hash'] != sample['content_hash']
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = invoke(program, *args, valid=False)
            assert b'incompatible' in result.stderr
            (cli / f'{path.stem}-{program}-stock-catalogue.log').write_bytes(result.stderr)
    views = sum(map(len, frames.values()))
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recordings': len(cases), 'checkpoints': views // 2, 'permitted_views': views,
        'recording_sha256': {path.stem: sha(path) for path in cases},
        'mutations_rejected_by_both_readers': rejected,
        'companion_catalogue_replay_sha256': {name: sha(path) for name, path in companion.items()},
        'companion_catalogue_validation': 'Session test verified with the fixture catalogue; both stock readers rejected the catalogue mismatch.',
    }


def differences(rust, native, prefix=''):
    if isinstance(rust, dict) and isinstance(native, dict) and rust.keys() == native.keys():
        return {field: values for key in rust
                for field, values in differences(rust[key], native[key], f'{prefix}.{key}').items()}
    return {} if rust == native else {prefix.lstrip('.'): {'rust': rust, 'native': native}}


def compare(rust, forge, xmage):
    rust_states = {path.stem: read(path) for path in (rust / 'projections').glob('*.json')}
    assert rust_states.keys() == expected_names()
    result = {}
    pins = read(PINS)
    rust_head, _ = (rust / 'project.revision').read_text().splitlines()
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'revision').read_text().strip() == pins[engine]['revision']
        native_head, _ = (run / 'project.revision').read_text().splitlines()
        # Bind each adapter to its own tested revision and the common rules and fixture inputs.
        adapter = f'tools/snapcaster-mage/{engine}/MagicAiSnapcasterMageTest.java'
        assert subprocess.check_output(['git', 'show', f'{native_head}:{adapter}'], cwd=ROOT) == (
            run / 'adapter.java').read_bytes()
        subprocess.run(['git', 'diff', '--quiet', native_head, rust_head, '--',
                        'Cargo.lock', 'Cargo.toml', 'crates/mtg-core', 'crates/mtg-cards/src',
                        'data', WINDOWS], cwd=ROOT, check=True)
        assert not (run / 'project-source.status').read_bytes()
        assert (run / 'input.json').read_bytes() == (ROOT / WINDOWS).read_bytes()
        native = {path.stem: read(path) for path in (run / 'projection').glob('*.json')}
        assert native.keys() == rust_states.keys()
        cases = [case for report in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        authored = [case for case in cases if case.get('classname', '').endswith('.MagicAiSnapcasterMageTest')]
        assert len(authored) == len(native)
        assert all(not (case.findall('failure') or case.findall('error')) for case in cases)
        originals = [case for case in cases if case not in authored]
        result[engine] = {
            'revision': pins[engine]['revision'],
            'project_head': native_head,
            'authored_cases': len(authored),
            'unchanged_upstream_cases': [{
                'class': case.get('classname'),
                'method': case.get('name'),
                'status': 'skipped' if case.findall('skipped') else 'passed',
            } for case in originals],
            'windows': {key: {
                'native': native[key],
                'differences': differences(rust_states[key], native[key]),
            } for key in sorted(native)},
        }
        assert all(not case.findall('skipped') for case in authored)
    raw = {path.stem: read(path) for path in (xmage / 'candidate-probes').glob('*.json')}
    assert raw.keys() == rust_states.keys()
    announce = {path.stem: read(path) for path in (forge / 'candidate-probes').glob('*.json')}
    assert announce.keys() == {f'casting-prohibition-{seat}' for seat in SEATS}
    assert all(probe == {'preliminary_offer': True, 'announcement_accepted': False}
               for probe in announce.values())
    return {'rust': rust_states, 'native': result, 'xmage_target_probes': raw,
            'forge_announcement_probes': announce}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['roster', 'development', 'replays', 'compare'])
    parser.add_argument('paths', nargs='+', type=Path)
    args = parser.parse_args()
    args.paths = [path.resolve() for path in args.paths]
    output = args.paths.pop()
    result = globals()[args.mode](*args.paths)
    write(output, result)
    if args.mode == 'compare':
        assert all(not row['differences'] for reference in result['native'].values()
                   for row in reference['windows'].values()), 'Unmatched native checkpoints'


if __name__ == '__main__':
    main()
