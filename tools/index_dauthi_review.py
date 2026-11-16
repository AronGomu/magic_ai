"""Seal the bounded Dauthi matrix review and seven pending upstream case dispositions."""
import datetime
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from verify_dauthi_review import verify as verify_review
from verify_pending_references import verify as verify_pending


def read(path):
    return json.loads(path.read_text())


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def main():
    output = ROOT / 'artifacts/dauthi-review-evidence.json'
    archive = ROOT / 'artifacts/checkpoint-archives/dauthi-review'
    assert not output.exists() and not archive.exists()
    review = verify_review()
    pending = verify_pending()
    assert read(ROOT / 'artifacts/dauthi-review-local/verification-first.json') == review
    assert read(ROOT / 'artifacts/mill-watchers-inspection/original-tests.json') == pending
    prior_path = ROOT / 'artifacts/dauthi-readiness-evidence.json'
    prior = read(prior_path)
    before_path = ROOT / 'artifacts/checkpoint-archives/before-dauthi-review/manifest.json'
    before = read(before_path)
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert before[path]['sha256'] == digest and sha(ROOT / before[path]['path']) == digest
            preserved[path] = before[path]
    inspection_path = ROOT / 'artifacts/mill-watchers-inspection/inspection.json'
    inspection = read(inspection_path)
    for path, digest in inspection['sources'].items():
        assert sha(ROOT / path) == digest
    pins = read(ROOT / 'data/reference-engines.json')
    native = {}
    for engine in ('xmage', 'forge'):
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pins[engine]['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        native[engine] = {'revision': pins[engine]['revision'], 'tracked_sources_unchanged': True}
    commands = read(ROOT / 'artifacts/dauthi-review-local/commands.json')
    assert len(commands) == 4
    for row in commands:
        assert row['exit_code'] == 0 and sha(ROOT / row['log']) == row['sha256']
    log = (ROOT / 'artifacts/dauthi-review-local/python-first.log').read_text()
    assert 'Ran 270 tests' in log and '\nOK\n' in log
    paths = {ROOT / p for p in ('tools/verify_dauthi_review.py', 'tools/verify_pending_references.py',
             'tools/run_mill_combat_reference.py', 'tools/index_dauthi_review.py', 'tools/build_card_matrix.py',
             'data/card-matrix.json', 'data/card-mechanic-reviews.json', 'docs/STATUS.md')}
    archive.mkdir()
    manifest = {}
    for path in sorted(paths):
        dest = archive / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    save(archive / 'manifest.json', manifest)
    files = paths | {prior_path, before_path, archive / 'manifest.json', inspection_path}
    files.update(ROOT / v['path'] for v in manifest.values())
    files.update(ROOT / v['path'] for v in before.values())
    files.update(ROOT / preserved.get(p, {'path': p})['path'] for p in prior['evidence'])
    files.update(ROOT / p for p in pending['evidence'])
    for directory in ('dauthi-review-local', 'mill-watchers-inspection', 'mill-combat-reference-original'):
        files.update(p for p in (ROOT / 'artifacts' / directory).rglob('*') if p.is_file())
    report = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__,
              'schema': 38, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
              'runtime_sources': prior['runtime_sources'], 'runtime_unchanged_from': bound(prior_path),
              'combined_native_report': prior['combined_native_report'], 'combined_counts': prior['combined_counts'],
              'new_native_comparison_count': 0, 'separate_chooser_finding': prior['separate_chooser_finding'],
              'card_review': review, 'pending_reference_inspection': bound(inspection_path),
              'pending_original_tests_passed': 7, 'new_original_test_executions': 1,
              'native_source_integrity': native, 'validation': commands,
              'python_tests': 270, 'retained_rust_tests': 577, 'baseline_preservation': preserved,
              'checkpoint_archive': str((archive / 'manifest.json').relative_to(ROOT)),
              'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
              'whole_card_or_deck_certified': False, 'full_goal_complete': False,
              'next': ['Implement committed mill events and mill watchers, with explicit optional graveyard return and source-identity checks.',
                       'Radiation/combat triggers and Zulaport/devour translations; full M1–M7 acceptance remains open.']}
    save(output, report)
    for path, digest in report['evidence'].items():
        assert sha(ROOT / path) == digest
    print(f'Sealed {len(files)} files; 68 reviewed cards; seven pending upstream cases with verified original passes')


if __name__ == '__main__':
    main()
