#!/usr/bin/env python3
"""Audit exact event evidence and before/after corpus conservation offline."""
from collections import Counter
import json
from pathlib import Path

from build_corpus import assemble, canonical_hash
from normalize_oracle import atomic_json
from reconcile_events import ROOT, load_verified, digest

BASE = Path('artifacts/corpus-event-reconciliation')


def read(path):
    return json.loads((ROOT / path).read_bytes())


def sha(path):
    return digest((ROOT / path).read_bytes())


def require(condition, message):
    if not condition:
        raise ValueError(message)


def audit():
    review = load_verified()
    saved = read(BASE / 'before/manifest.json')
    for item in saved.values():
        require(sha(item['path']) == item['sha256'], 'Changed historical checkpoint')
    old = read(saved['data/corpus/normalized-union.json']['path'])
    current = read('data/corpus/normalized-union.json')
    catalog = read('data/oracle/bulk-catalog.json')
    inventories = {p.parent.name: json.loads(p.read_bytes())
                   for p in sorted((ROOT / 'data/corpus').glob('*/inventory.json'))}
    rebuilt = assemble(inventories, catalog, event_aliases=review['event_aliases'],
                       event_platforms=review['event_platforms'])
    require(rebuilt == {k: v for k, v in current.items() if k != 'input_hashes'},
            'Normalized union differs from fresh evidence-bound assembly')
    for path, expected in current['input_hashes'].items():
        require(sha(path) == expected, 'Stale normalized union input: ' + path)
    require(set(old['variants']) == set(current['variants']), 'Variant identity was lost or added')
    require(all(old['variants'][v]['cards'] == current['variants'][v]['cards'] for v in old['variants']),
            'Normalized card quantities changed')
    # Additional provenance fields must not change even one older observation,
    # including which normalized list that observation describes.
    added = {'dataset', 'source_event', 'event_date', 'event', 'player', 'platform'}
    before = Counter(canonical_hash([s['variant_id'], o])
                     for s in old['submissions'].values() for o in s['observations'])
    after = Counter(canonical_hash([s['variant_id'], {k: v for k, v in o.items() if k not in added}])
                    for s in current['submissions'].values() for o in s['observations'])
    require(before == after, 'Original observation or its list association changed')
    old_taxonomy = read(saved['data/corpus/taxonomy.json']['path'])
    taxonomy = read('data/corpus/taxonomy.json')
    for identity, assignment in taxonomy['assignments'].items():
        for key in ('status', 'archetype_paths', 'membership_verified', 'basis'):
            require(assignment[key] == old_taxonomy['assignments'][identity][key],
                    'Reconciliation changed variant selection: ' + identity)
    require({r['dataset'] for r in taxonomy['labels']} <= set(inventories),
            'Taxonomy lost the original publisher')
    require(taxonomy['classifier_sha256'] == sha('tools/reconcile_taxonomy.py'), 'Stale taxonomy classifier')
    matrix = read('data/card-matrix.json')
    prior_cards = {c['oracle_id']: c for c in read(saved['data/card-matrix.json']['path'])['cards']}
    require(set(prior_cards) == {c['oracle_id'] for c in matrix['cards']}, 'Candidate card pool changed')
    for card in matrix['cards']:
        for key in ('oracle_evidence_hash', 'snapshot_legacy_legality', 'historical_legality',
                    'mechanics', 'mechanic_review', 'tests', 'implementation', 'validation', 'remaining_interactions'):
            require(card[key] == prior_cards[card['oracle_id']][key], 'Card support status changed')
    for generated in (taxonomy, matrix):
        for path, expected in generated['input_hashes'].items():
            require(sha(path) == expected, 'Stale derived inventory input: ' + path)
    require(not current['complete_all_variants'] and not taxonomy['complete_all_variants']
            and not matrix['complete_all_variants'] and not matrix['whole_card_support_certified'],
            'Reconciliation must not certify the release pool or cards')
    report = {
        'schema': 1, 'scope': 'Offline event-link reconciliation and conservation; no full-scope or card certification.',
        'verified_cross_source_events': review['summary']['verified_cross_source_events'],
        'primary_lists_with_verified_paper_event': review['summary']['primary_lists_with_verified_cross_source_event'],
        'before_submission_groups': len(old['submissions']), 'after_submission_groups': len(current['submissions']),
        'source_observations_preserved': sum(before.values()), 'normalized_variants_preserved': len(old['variants']),
        'candidate_card_identities_preserved': len(prior_cards),
        'shared_events_with_date_conflicts': sum('conflicting event dates' in g['reasons'] for g in review['groups']),
        'different_list_review_items': len(current['submission_review']),
        'remaining_unverified_platform_lists': sum(r['reason'] == 'paper or MTGO platform unverified'
                                                   for r in current['source_review']),
        'unchanged': ['all original observation fields and their variant association', 'all normalized card quantities',
                      'all variant selection and membership statuses', 'all Oracle/card mechanic/support statuses'],
        'input_hashes': {p: sha(p) for p in (
            'data/corpus/event-reconciliation.json', 'data/corpus/normalized-union.json',
            'data/corpus/taxonomy.json', 'data/corpus/taxonomy-review.json', 'data/card-matrix.json',
            str(BASE / 'before/manifest.json'), 'tools/test_event_reconciliation.py', 'tools/test_taxonomy.py',
            'artifacts/event-reconciliation-python-tests.log')},
        'auditor_sha256': digest(Path(__file__).read_bytes()),
    }
    atomic_json(ROOT / BASE / 'audit.json', report)
    print(json.dumps({k: v for k, v in report.items() if k not in ('input_hashes', 'unchanged')}))


if __name__ == '__main__':
    audit()
