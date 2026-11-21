"""Measure the definition gap against the frozen A01 scope and assigned base."""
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
from build_oracle_catalog import read_cards
from build_selected_pool import encoded
from freeze_selected_pool import sha as hash_bytes

BASE = 'c31a67e69d2a45fa5f9dabb66ec0a33b364dee53'
ORACLE_ID = 'c7b044c3-3cfa-407e-bf20-2875e8e04b7b'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
REGISTRY = 'crates/mtg-cards/src/brazen_borrower_family.rs'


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


def audit():
    live = build()
    paths = [POOL, ADMISSION, BACKLOG, RULES]
    shared = [key for key in live['inputs'] if not key.endswith('.rs')]
    subprocess.run(['git', 'diff', '--quiet', BASE, '--', *paths, *shared], cwd=ROOT, check=True)
    pool, admission = read(POOL), read(ADMISSION)
    selected = set(pool['selected_card_ids'])
    identity = pool['matrix'][ORACLE_ID]
    assert identity == read(BACKLOG)['identities'][ORACLE_ID]['frozen_matrix']
    binding = identity['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(c for c in read_cards(ROOT / binding['path']) if c.get('oracle_id') == ORACLE_ID)
    assert hash_bytes(encoded(oracle)) == binding['object_sha256'] == identity['oracle_object_hash']
    assert sha(ROOT / RULES) == pool['rules_source_hash']

    def registered(report):
        return {row['oracle_id'] for row in report['cards'] if row['definition_registered']} & selected

    before, after = registered(baseline()), registered(live)
    assert after - before == {ORACLE_ID} and before < after
    gaps = [Counter(), Counter()]
    changes, copies_by_zone = Counter(), Counter()
    sole = {}
    for key, variant in pool['variants'].items():
        cards = set(variant['main']) | set(variant['sideboard'])
        initial, current = cards - before, cards - after
        gaps[0][len(initial)] += 1
        gaps[1][len(current)] += 1
        if ORACLE_ID not in cards:
            continue
        changes[f'{len(initial)} to {len(current)}'] += 1
        copies = {zone: variant[zone].get(ORACLE_ID, 0) for zone in ('main', 'sideboard')}
        for zone, count in copies.items():
            copies_by_zone[zone] += bool(count)
        if not current:
            scope = admission[key]
            assert initial == {ORACLE_ID} and scope['scope_accepted'] and not scope['play_accepted']
            sole[key] = {
                'copies': copies,
                'missing_at_base': sorted(initial),
                'missing_after_registration': sorted(current),
                **{field: scope[field] for field in ('scope_accepted', 'play_accepted', 'play_errors')},
            }
    assert (len(selected), len(pool['variants']), len(sole)) == (745, 1595, 11)
    assert [len(before), len(after)] == [95, 96] and [d[0] for d in gaps] == [70, 81]
    return {
        'scope': 'Oracle identity definition presence in both main decks and sideboards',
        'base_commit': BASE,
        'name': identity['name'],
        'oracle_id': ORACLE_ID,
        'oracle_source_binding': binding,
        'faces': identity['faces'],
        'paragraphs': [{k: p[k] for k in ('face', 'paragraph_id', 'oracle_text')}
                       for p in identity['ability_review']],
        'inputs_sha256': {path: sha(ROOT / path) for path in [*paths, REGISTRY]},
        'selected_identities': len(selected),
        'selected_definitions_before_after': [len(before), len(after)],
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants_before_after': [d[0] for d in gaps],
        'variant_counts_by_missing_identities_before_after': gaps,
        'affected_variants_by_zone': copies_by_zone,
        'affected_variant_gap_changes': changes,
        'sole_gap_variants': sole,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    args.output.write_text(json.dumps(audit(), indent=2, sort_keys=True, ensure_ascii=False) + '\n')
