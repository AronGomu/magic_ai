"""Reproduce the Oracle-ID definition gap audit at the Delver checkpoint."""
import argparse
from collections import Counter
import io
import json
from pathlib import Path
import runpy
import subprocess
import tarfile
from tempfile import TemporaryDirectory

from audit_coverage_reconcile import ROOT, build, read, sha


BASE = 'fc924b775c51aa52a930e2da662a23479f3c4bec'
ORACLE_ID = 'edd531b9-f615-4399-8c8c-1c5e18c4acbf'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/delver_family.rs'


def baseline():
    archive = subprocess.check_output([
        'git', 'archive', BASE, 'crates/mtg-cards/src', 'tools/audit_coverage_reconcile.py',
    ], cwd=ROOT)
    with TemporaryDirectory() as directory:
        source = Path(directory)
        with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
            tree.extractall(source, filter='data')
        for name in ('data', 'docs'):
            (source / name).symlink_to(ROOT / name, target_is_directory=True)
        old = runpy.run_path(str(source / 'tools/audit_coverage_reconcile.py'))['build']
        old.__globals__['ROOT'] = source
        return old()


def registered(report, selected):
    return {row['oracle_id'] for row in report['cards'] if row['definition_registered']} & selected


def audit():
    live = build()
    shared = [key for key in live['inputs'] if not key.endswith('.rs')]
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', POOL, ADMISSION, BACKLOG, RULES, *shared],
                   cwd=ROOT, check=True)
    frozen = read(POOL)
    admission = read(ADMISSION)
    identity = frozen['matrix'][ORACLE_ID]
    assert identity == read(BACKLOG)['identities'][ORACLE_ID]['frozen_matrix']
    assert sha(ROOT / identity['oracle_source_binding']['path']) == identity['oracle_source_binding']['file_sha256']
    assert sha(ROOT / RULES) == frozen['rules_source_hash']
    selected = set(frozen['selected_card_ids'])
    before, after = registered(baseline(), selected), registered(live, selected)
    assert after == before | {ORACLE_ID} and ORACLE_ID not in before
    gaps = [Counter(), Counter()]
    changes = Counter()
    sole = {}
    counts = Counter()
    for key, variant in frozen['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        initial, current = cards - before, cards - after
        gaps[0][len(initial)] += 1
        gaps[1][len(current)] += 1
        if ORACLE_ID not in cards:
            continue
        changes[f'{len(initial)} to {len(current)}'] += 1
        copies = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
        for zone, count in copies.items():
            counts[zone] += bool(count)
        if not current:
            assert initial == {ORACLE_ID}
            scope = admission[key]
            assert scope['scope_accepted'] and not scope['play_accepted']
            sole[key] = {
                'copies': copies,
                'missing_at_base': sorted(initial),
                'missing_after_registration': sorted(current),
                **{field: scope[field] for field in ('scope_accepted', 'play_accepted', 'play_errors')},
            }
    assert len(selected) == 745 and len(frozen['variants']) == 1595
    assert [len(before), len(after)] == [94, 95] and [d[0] for d in gaps] == [43, 70]
    assert len(sole) == 27
    return {
        'scope': 'Oracle identity definition presence in both main decks and sideboards',
        'base_commit': BASE,
        'name': identity['name'],
        'oracle_id': ORACLE_ID,
        'definition_sha256': identity['oracle_object_hash'],
        'oracle_source_binding': identity['oracle_source_binding'],
        'faces': identity['faces'],
        'paragraphs': [{key: p[key] for key in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'rules_source': {'path': RULES, 'sha256': frozen['rules_source_hash']},
        'inputs_sha256': {path: sha(ROOT / path) for path in (POOL, ADMISSION, BACKLOG, REGISTRY)},
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(frozen['variants']),
        'definition_complete_variants_before_after': [d[0] for d in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_main_deck_variants': counts['main'],
        'affected_sideboard_variants': counts['sideboard'],
        'affected_variant_gap_changes': changes,
        'sole_gap_variants': sole,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
