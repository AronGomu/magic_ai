"""Verify End of the Hunt against the frozen roster, stock readers, and pinned engines."""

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
NAME = 'End of the Hunt'
IDENTITY = '74b8182e-54be-444a-97b1-84fc5fd3c290'
COMPANION = 'd92714c0-4e22-47f9-a4d4-405894e734d0'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
PINS = 'data/reference-engines.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
WINDOWS = 'fixtures/end-of-the-hunt/windows.json'
SCOPE = 'tools/end-of-the-hunt'
SEATS = ('One', 'Two')
PROMPT = 'ExileGreatestManaValuePermanent'
SUITE = 'MagicAiEndOfTheHuntTest'
RULE_NUMBERS = (
    '110.2', '115.1a', '115.10a', '117.1a', '117.2e', '202.3', '202.3a', '202.3b', '202.3e',
    '307.1', '400.2', '400.7', '406.2', '601.2c', '601.2e', '601.2f', '601.2g', '601.2h',
    '608.2b', '608.2c', '608.2d', '609.3', '614.6', '701.13a', '702.11c', '702.11d',
    '702.12b', '704.5d',
)
ORIGINALS = {
    'forge': 'forge.ai.AiIllegalTargetCastTest#noTargetsMeansNothingIsPaidAndTheAiRemembers',
    'xmage': 'org.mage.test.cards.targets.HexproofPlayerTest#veilOfSummerOpponentCantTargetTest',
}


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
    pool, backlog, admission = map(read, (POOL, BACKLOG, ADMISSION))
    frozen, owner = pool['matrix'][IDENTITY], backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['whole_card_support_certified'] and not frozen['deck_limit_exception']
    assert not owner['semantic_references'] and not frozen['keyword_rule_bindings']
    assert pool['matrix'][COMPANION]['name'] == "Shredder's Technique"
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    ticket = (ROOT / owner['ticket']).read_text()
    assert IDENTITY in ticket and frozen['oracle_object_hash'] in ticket
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and not face['keywords']
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert list(exact.values()) == [face['oracle_text']]
    assert all(paragraph in ticket for paragraph in exact)

    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    audit = build()
    registered = {row['name'] for row in audit['cards'] if row['definition_registered']}
    card, = [row for row in audit['cards'] if row['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert current - registered == {'Veil of Summer', 'Rough', 'Tumble'} and registered <= current

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(side['name'] for side in pool['matrix'][key]['faces'])])}

    base_selected, now_selected = selected(old), selected(current)
    assert now_selected == base_selected | {IDENTITY} and COMPANION not in now_selected
    counters = [Counter(), Counter(), Counter()]
    affected = {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - base_selected, members - now_selected
        for counter, missing in zip(counters, (prior, later, later - {COMPANION}), strict=True):
            counter[len(missing)] += 1
        if IDENTITY in members:
            assert prior == {IDENTITY, COMPANION} and later == {COMPANION}
            assert not admission[key]['play_accepted']
            affected[key] = {
                'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
                'copies': {zone: {pool['matrix'][card]['name']: variant[zone].get(card, 0)
                                  for card in (IDENTITY, COMPANION)} for zone in ('main', 'sideboard')},
                'missing_before': sorted(prior),
                'missing_after': sorted(later),
                'production_play_accepted': False,
            }
    assert set(affected) == set(frozen['source_list_usage']) and len(affected) == 2
    assert len(pool['variants']) == 1595 and [counter[0] for counter in counters] == [340, 340, 343]
    inputs = set(audit['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS, owner['ticket']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_definitions': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(base_selected), 'current': len(now_selected)},
        'frozen_variants': len(pool['variants']),
        'affected_variants': affected,
        'missing_definition_histograms': dict(zip(('base', 'current', 'projected_with_companion'), counters, strict=True)),
        'definition_complete_variants': dict(zip(
            ('base', 'current', 'projected_with_companion'), (counter[0] for counter in counters), strict=True)),
        'qualification_granted': False,
    }


def replays(run, binaries):
    cli = run / 'cli'
    cli.mkdir()

    def invoke(program, *args, success=True):
        result = subprocess.run([binaries.resolve() / program, *map(str, args)], capture_output=True)
        if success:
            assert result.returncode == 0, result.stderr.decode()
        else:
            assert result.returncode != 0 and not result.stdout
        return result

    def check_recording(path):
        assert b'Rules replay verified' in invoke('mtg-runner', 'rules-verify', path).stdout
        recording = read(path)
        hashes, ranked_choices = [], 0
        for index, checkpoint in enumerate(recording['checkpoints']):
            resolution = checkpoint['resolution_prompt']
            ranked = resolution and resolution.get(PROMPT)
            ranked_choices += bool(ranked)
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                replay = json.loads(raw)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                elif ranked:
                    assert frame['prompt'] == {'Resolution': resolution} and ranked['actor'] == seat
                for decision, decision_index in ((frame['previous_decision'], index - 1),
                                                  (frame['next_decision'], index)):
                    if 0 <= decision_index < len(recording['case']['decisions']):
                        expected = recording['case']['decisions'][decision_index]
                        assert decision['actor'] == expected['actor']
                        assert decision['action'] == (expected['action'] if expected['actor'] == seat else None)
                    else:
                        assert decision is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
                assert b'"random_outcomes"' not in raw and b'"libraries"' not in raw
                hashes.append(sha256(raw).hexdigest())
        last = len(recording['checkpoints']) - 1
        inspection = json.loads(invoke('mtg-desktop', path, '--frame', last, '--inspect').stdout)
        assert inspection['inspection']['Game']['checkpoint'] == recording['checkpoints'][-1]
        return path.stem, {'frames_sha256': hashes, 'ranked_exile_choices': ranked_choices}

    cases = sorted((run / 'recordings').glob('*.json'))
    names = [window['name'] for window in read(WINDOWS)] + ['bot-tie', 'exchanged-control', 'off-turn', 'countered']
    assert {path.stem for path in cases} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)
    mutations = sorted((run / 'rejected').glob('*.json'))
    assert {path.stem for path in mutations} == {
        f'{name}-{seat}' for name in ('out-of-set', 'wrong-actor', 'changed-candidates', 'changed-observation')
        for seat in SEATS
    }
    for path in mutations:
        for program in ('mtg-runner', 'mtg-desktop'):
            args = ('rules-verify', path) if program == 'mtg-runner' else (path,)
            result = invoke(program, *args, success=False)
            (cli / f'{path.stem}-{program}.log').write_bytes(result.stderr)
    sample = read(cases[0])
    return {
        'engine_source_hash': sample['engine_source_hash'], 'definitions_content_hash': sample['content_hash'],
        'recordings': len(cases), 'desktop_perspectives': sum(len(row['frames_sha256']) for row in frames.values()),
        'checkpoints': sum(len(row['frames_sha256']) // 2 for row in frames.values()),
        'ranked_exile_choices': sum(row['ranked_exile_choices'] for row in frames.values()),
        'desktop_explicit_inspections': len(cases), 'rejected_by_both_cli_readers': [path.stem for path in mutations],
    }


def compare(rust, forge, xmage):
    def projections(folder):
        return {path.stem: read(path) for path in folder.glob('*.json')}

    expected = {f"{row['name']}-{seat}" for row in read(WINDOWS) for seat in SEATS}
    reference = projections(rust / 'projections')
    assert reference.keys() == expected
    report = {'rust': reference, 'engines': {}}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert not (run / 'project-source.status').read_bytes()
        assert not (run / 'direct-originals.log').read_bytes()
        commit, tree = (run / 'project.revision').read_text().splitlines()
        assert subprocess.check_output(['git', 'rev-parse', commit + '^{tree}'], cwd=ROOT, text=True).strip() == tree
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / SCOPE / engine / f'{SUITE}.java')
        assert (run / 'runner.sha256').read_text().split()[0] == sha(ROOT / SCOPE / 'run-native.sh')
        pin = (run / 'revision').read_text().strip()
        assert pin == read(PINS)[engine]['revision']
        cases = [case for xml in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(xml).iter('testcase')]
        assert all(case.find(tag) is None for case in cases for tag in ('failure', 'error', 'skipped'))
        authored = [case for case in cases if case.get('classname').endswith('.' + SUITE)]
        originals = [f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in authored]
        assert len(authored) == len(expected) and originals == [ORIGINALS[engine]]
        native = projections(run / 'projection')
        assert native.keys() == expected
        differences = {name: {'rust': reference[name], engine: native[name]} for name in sorted(expected)
                       if native[name] != reference[name]}
        report['engines'][engine] = {
            'revision': pin, 'project_commit': commit, 'project_tree': tree,
            'archive_sha256': (run / 'archive.sha256').read_text().strip(),
            'authored_windows': len(authored), 'direct_originals': [],
            'bounded_originals_passed': originals,
            'matched_windows': sorted(expected - differences.keys()), 'differences': differences,
        }
    return report


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for command, args in [('roster', ('before', 'after')), ('replays', ('run', 'binaries')),
                          ('compare', ('rust', 'forge', 'xmage'))]:
        call = sub.add_parser(command)
        for arg in (*args, 'out'):
            call.add_argument(arg, type=Path)
    args = cli.parse_args()
    if args.task == 'roster':
        result = roster(args.before, args.after)
    elif args.task == 'replays':
        result = replays(args.run, args.binaries)
    else:
        result = compare(args.rust, args.forge, args.xmage)
    write(args.out, result)
    if args.task == 'compare' and any(row['differences'] for row in result['engines'].values()):
        sys.exit(f'Pinned engine comparison differed. See {args.out}')
