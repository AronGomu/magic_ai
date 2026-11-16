"""Create a ticket-local schema-41 coverage index, pending integrator promotion."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from compare_damage_scenarios import ROOT
from run_featured_self_play import source_hashes
from verify_coverage_reconcile import read, verify
from verify_veil_original import verify as verify_veil
from audit_coverage_reconcile import build


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def preserve(evidence, archives):
    """Keep each prior logical path/digest, resolving only to byte-identical originals."""
    bindings = {}
    for logical, expected in sorted(evidence.items()):
        choices = [logical] + archives.get(expected, [])
        actual = next((p for p in choices if (ROOT/p).is_file() and digest(ROOT/p) == expected), None)
        assert actual is not None, f'No preserved original for {logical}: {expected}'
        bindings[logical] = {'path': actual, 'sha256': expected}
    return bindings


def create(output, evidence_dir):
    output, evidence_dir = output.absolute(), evidence_dir.absolute()
    assert not output.exists()
    prior_path = 'artifacts/devour-native-evidence.json'
    prior = read(prior_path)
    assert prior['schema'] == 41
    assert source_hashes() == prior['runtime_sources']
    reconciliation, veil = verify(), verify_veil()
    coverage = build()
    assert coverage == json.loads((evidence_dir/'coverage-final.json').read_text())
    admission = json.loads((evidence_dir/'admission-final/verification.json').read_text())
    assert admission['unchanged'] and len(admission['decks']) == 20
    log = (evidence_dir/'python-final.log').read_text()
    matches = re.findall(r'Ran (\d+) tests? in ', log)
    assert len(matches) == 1 and int(matches[0]) == 319 and '\nOK\n' in log and not re.search(r'FAILED|skipped=', log)
    archives = {}
    for manifest in sorted((ROOT/'artifacts/checkpoint-archives').rglob('manifest.json')):
        data = json.loads(manifest.read_text())
        if isinstance(data, dict):
            for row in data.values():
                if isinstance(row, dict) and 'path' in row and 'sha256' in row:
                    archives.setdefault(row['sha256'], []).append(row['path'])
    preserved = preserve(prior['evidence'], archives)
    combined = read(prior['combined_native_report'])
    assert len(combined['scenarios']) == 329
    assert sum(all(r['matches'].values()) for r in combined['scenarios']) == 314
    assert combined['explicit_discrepancies'] == 15
    paths = set(evidence_dir.rglob('*'))
    paths.update(ROOT/p for p in source_hashes())
    paths.update(ROOT/r['path'] for r in preserved.values())
    paths.update(ROOT/p for p in coverage['inputs'])
    paths.update(ROOT/p for p in [prior_path, 'data/references/completed-mill-death-ledger.json',
        'data/references/mill-watchers-fixtures.json', 'data/references/supplier-fixtures.json',
        'tools/verify_coverage_reconcile.py', 'tools/test_coverage_reconcile.py',
        'tools/audit_coverage_reconcile.py', 'tools/check_coverage_deck_admission.py',
        'tools/index_coverage_reconcile.py', 'tools/test_coverage_index.py',
        'docs/coverage/P01.md', 'tickets/parallel-implementation/p01-reconcile-card-implementation-and-qualification-coverage.md'])
    evidence = {str(p.relative_to(ROOT)): digest(p) for p in sorted(paths) if p.is_file() and p != output}
    report = {'scope': __doc__, 'schema': 41, 'promotion': 'pending integrator review',
              'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
              'runtime_sources': source_hashes(), 'prior_index': {'path': prior_path, 'sha256': digest(ROOT/prior_path)},
              'prior_evidence_bindings': preserved, 'prior_entries_preserved': len(preserved),
              'baseline_preservation': {p: row for p, row in preserved.items() if p != row['path']},
              'combined_native_report': prior['combined_native_report'], 'combined_counts': prior['combined_counts'],
              'separate_chooser_finding': prior['separate_chooser_finding'],
              'retained_rust_tests': 620, 'rust_tests_rerun': False, 'python_tests': int(matches[0]),
              'reconciliation': reconciliation, 'veil_original_tests': veil['original_tests_passed'],
              'evidence': evidence, 'whole_card_or_deck_certified': False, 'full_goal_complete': False}
    assert source_hashes() == prior['runtime_sources']
    with output.open('x') as stream:
        json.dump(report, stream, indent=2, sort_keys=True); stream.write('\n')
    verify_index(output)
    return report


def verify_index(path):
    report = json.loads(path.read_text())
    prior = read(report['prior_index']['path'])
    assert digest(ROOT/report['prior_index']['path']) == report['prior_index']['sha256']
    assert report['schema'] == 41 and report['runtime_sources'] == source_hashes() == prior['runtime_sources']
    for key in ('engine_source_hash', 'content_hash', 'combined_counts', 'separate_chooser_finding', 'combined_native_report'):
        assert report[key] == prior[key]
    assert not report['whole_card_or_deck_certified'] and not report['full_goal_complete']
    assert report['promotion'] == 'pending integrator review'
    assert set(report['prior_evidence_bindings']) == set(prior['evidence'])
    assert report['prior_entries_preserved'] == len(prior['evidence'])
    for logical, row in report['prior_evidence_bindings'].items():
        assert row['sha256'] == prior['evidence'][logical] == digest(ROOT/row['path'])
        assert report['evidence'][row['path']] == row['sha256']
    for p, expected in report['evidence'].items():
        assert digest(ROOT/p) == expected, p
    return len(report['evidence'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--evidence-dir', type=Path)
    parser.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.verify:
        print('Verified evidence files:', verify_index(args.output))
    else:
        assert args.evidence_dir is not None
        report = create(args.output, args.evidence_dir)
        print('Indexed', len(report['evidence']), 'files; preserved', report['prior_entries_preserved'], 'prior entries; promotion pending')
