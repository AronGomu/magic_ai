"""Verify the frozen Shredder's Technique identity, replay views, and native windows."""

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

BASE = '83116a8c509ee9a0bc5da6f81b18fca0e6b64177'
NAME = "Shredder's Technique"
IDENTITY = 'd92714c0-4e22-47f9-a4d4-405894e734d0'
END_OF_THE_HUNT = '74b8182e-54be-444a-97b1-84fc5fd3c290'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
PINS = 'data/reference-engines.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/shredders-technique/windows.json'
RULE_NUMBERS = ('115.1a', '117.1a', '118.9', '118.11', '202.3', '307.1', '400.2',
                '400.7', '509.1h', '509.2', '601.2a', '601.2b', '601.2c', '601.2f', '601.2h',
                '608.2b', '608.2h', '614.6', '701.8a', '701.8c', '702.12b',
                '702.190a', '702.190b', '704.5a', '704.5d', '707.10')
SEATS = ('One', 'Two')
EXTRA_REPLAYS = ('rust-sneak-window', 'rust-bot-sneak', 'rust-sneak-with-stack',
                 'rust-gained-hexproof', 'rust-lethal-life-loss')


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    assert 'End of the Hunt' not in current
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
    assert not oracle.get('all_parts') and face['keywords'] == ['Sneak']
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
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(side['name'] for side in pool['matrix'][key]['faces'])])}

    old_selected, current_selected = selected(old), selected(current)
    assert current_selected == old_selected | {IDENTITY} and END_OF_THE_HUNT not in current_selected
    histograms = [Counter(), Counter(), Counter()]
    affected = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior = members - old_selected
        later = members - current_selected
        combined = later - {END_OF_THE_HUNT}
        for h, missing in zip(histograms, (prior, later, combined)):
            h[len(missing)] += 1
        if IDENTITY in members:
            assert not admission[key]['play_accepted']
            affected[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')},
                'missing_before': sorted(prior), 'missing_after': sorted(later),
                'missing_with_end_of_the_hunt': sorted(combined), 'production_play_accepted': False,
            }
    assert len(pool['variants']) == 1595 and len(pool['selected_card_ids']) == 745
    assert [hist[0] for hist in histograms] == [340, 341, 343]
    assert set(affected) == set(frozen['source_list_usage'])
    complete = [key for key, row in affected.items() if not row['missing_after']]
    crossover = [key for key, row in affected.items()
                 if row['missing_after'] and not row['missing_with_end_of_the_hunt']]
    assert len(complete) == 1 and len(crossover) == 2 and len(affected) == 3
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                  owner['ticket'], backlog['identities'][END_OF_THE_HUNT]['ticket']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_definitions': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_selected), 'current': len(current_selected)},
        'frozen_variants': len(pool['variants']),
        'missing_definition_histograms': dict(zip(('base', 'current', 'with_end_of_the_hunt'), histograms)),
        'definition_complete_variants': dict(zip(('base', 'current', 'with_end_of_the_hunt'),
                                                 (hist[0] for hist in histograms))),
        'affected_variants': affected, 'new_definition_complete_variants': complete,
        'variants_with_separate_end_of_the_hunt': crossover, 'qualification_granted': False,
    }


def development(run, binary):
    pool = read(POOL)
    names = catalogue(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    def stock_name(identity):
        row = pool['matrix'][identity]
        return next(name for name in [row['name'], *(side['name'] for side in row['faces'])] if name in names)

    key, = read(run / 'identity-a01.json')['new_definition_complete_variants']
    deck = {zone: {stock_name(card): count for card, count in pool['variants'][key][zone].items()}
            for zone in ('main', 'sideboard')}
    assert all(len(deck[zone]) == len(pool['variants'][key][zone]) for zone in deck)
    assert [sum(deck[zone].values()) for zone in ('main', 'sideboard')] == [60, 15]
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
                game = json.loads(raw)
                assert game['verified'] and game['inspection'] is None
                frame = game['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for key, decision_index in [('previous_decision', index - 1), ('next_decision', index)]:
                    if 0 <= decision_index < len(decisions):
                        original = decisions[decision_index]
                        assert frame[key]['actor'] == original['actor']
                        assert frame[key]['action'] == (original['action'] if original['actor'] == seat else None)
                    else:
                        assert frame[key] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
                assert b'"random_outcomes"' not in raw and b'"libraries"' not in raw
                hashes.append(sha256(raw).hexdigest())
        final = len(recording['checkpoints']) - 1
        raw = invoke('mtg-desktop', path, '--frame', final, '--inspect').stdout
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == recording['checkpoints'][-1]
        return path.stem, hashes

    cases = sorted((run / 'recordings').glob('*.json'))
    names = [row['name'] for row in read(WINDOWS)] + list(EXTRA_REPLAYS)
    assert {path.stem for path in cases} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)
    rejected = []
    for seat_index, seat in enumerate(SEATS):
        fixture = run / f'recordings/sneak-creature-{seat}.json'
        illegal, view = read(fixture), read(fixture)
        index, = [i for i, entry in enumerate(illegal['case']['decisions']) if 'PayWithManaAbilities' in entry['action']]
        paid = illegal['case']['decisions'][index]['action']['PayWithManaAbilities']['action']['CastPaid']
        paid['payment']['AlternativeAndMana']['alternative']['Sneak']['attacker'] = paid['target']['Object']
        view['checkpoints'][index + 1]['observations'][1 - seat_index]['state']['own_hand'].append(
            view['checkpoints'][index + 1]['observations'][seat_index]['state']['own_hand'][0])
        for name, recording in [(f'illegal-attacker-{seat}', illegal), (f'leaked-opponent-hand-{seat}', view)]:
            path = cli / f'{name}.json'
            write(path, recording)
            for program in ('mtg-runner', 'mtg-desktop'):
                args = ('rules-verify', path) if program == 'mtg-runner' else (path,)
                result = invoke(program, *args, valid=False)
                (cli / f'{name}-{program}.log').write_bytes(result.stderr)
            rejected.append(name)
    sample = read(cases[0])
    views = sum(map(len, frames.values()))
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recordings': len(cases), 'checkpoints': views // 2, 'permitted_views': views,
        'recording_sha256': {path.stem: sha(path) for path in cases},
        'mutations_rejected_by_both_readers': rejected,
    }


def native_results(run, engine):
    assert (run / 'exit').read_text().strip() == '0', run
    assert (run / 'revision').read_text().strip() == read(PINS)[engine]['revision']
    reports = [ElementTree.parse(path).getroot() for path in sorted((run / 'reports').glob('TEST-*.xml'))]
    expected = {'MagicAiShreddersTechniqueTest': 20}
    if engine == 'xmage':
        expected['SneakTest'] = 9
    assert {row.attrib['name'].split('.')[-1]: int(row.attrib['tests']) for row in reports} == expected
    for row in reports:
        assert all(row.attrib[key] == '0' for key in ('failures', 'errors', 'skipped')), run
    return {
        'revision': (run / 'revision').read_text().strip(),
        'native_tests': {row.attrib['name']: [case.get('name') for case in row.findall('testcase')]
                         for row in reports},
        'original_discovery': (run / 'originals.log').read_text().splitlines(),
    }


def compare(rust, forge, xmage):
    engines = {'forge': native_results(forge, 'forge'), 'xmage': native_results(xmage, 'xmage')}
    native_paths = {'forge': forge / 'projection', 'xmage': xmage / 'projection'}
    names = {f"{row['name']}-{seat}.json" for row in read(WINDOWS) for seat in SEATS}
    paths = {**native_paths, 'rust': rust / 'projections'}
    assert all({p.name for p in directory.glob('*.json')} == names for directory in paths.values())
    cases = {}
    for name in sorted(names):
        samples = {engine: read(path / name) for engine, path in paths.items()}
        matches = {engine: samples[engine] == samples['rust'] for engine in engines}
        cases[Path(name).stem] = {'projection': samples['rust'], 'matches': matches,
                                  'differences': {engine: sample for engine, sample in samples.items()
                                                  if engine in matches and not matches[engine]}}
    return {'engines': engines, 'cases': cases,
            'matching_windows': {engine: sum(row['matches'][engine] for row in cases.values())
                                 for engine in engines}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('roster', 'development', 'replays', 'compare'))
    parser.add_argument('paths', nargs='+', type=Path)
    args = parser.parse_args()
    functions = {'roster': roster, 'development': development, 'replays': replays, 'compare': compare}
    *inputs, output = (path.resolve() for path in args.paths)
    write(output, functions[args.mode](*inputs))


if __name__ == '__main__':
    main()
