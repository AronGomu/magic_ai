#!/usr/bin/env python3
"""Generate the candidate card work inventory without inferring playable support.
Oracle keywords/text are evidence for human mechanic review, not an automatically
certified mechanic classification or a release scope decision.
"""
import json
from collections import defaultdict
from pathlib import Path
from build_corpus import canonical_hash
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]


def build(union, catalog, reviewed=None):
    reviewed = reviewed or {}
    names = defaultdict(list)
    for name, identity in catalog['names'].items():
        names[identity].append(name)
    uses = defaultdict(lambda: {'variants': set(), 'submissions': set(), 'zones': set(), 'sources': set()})
    for variant_id, variant in union['variants'].items():
        for zone, cards in variant['cards'].items():
            for identity in cards:
                if identity not in catalog['objects']:
                    raise ValueError('Missing Oracle object: ' + identity)
                row = uses[identity]
                row['variants'].add(variant_id)
                row['zones'].add(zone)
                for submission_id in variant['submissions']:
                    submission = union['submissions'][submission_id]
                    if submission['variant_id'] != variant_id:
                        raise ValueError('Inconsistent submission variant')
                    row['submissions'].add(submission_id)
                    for observation in submission['observations']:
                        row['sources'].add(observation['source'])
    rows = []
    for identity, uses_row in sorted(uses.items()):
        card = catalog['objects'][identity]
        faces = card.get('card_faces') or [card]
        evidence = {k: card.get(k) for k in ('name', 'layout', 'type_line', 'mana_cost', 'keywords', 'oracle_text')}
        evidence['faces'] = [{k: face.get(k) for k in ('name', 'type_line', 'mana_cost', 'oracle_text', 'power', 'toughness')} for face in faces]
        review = reviewed.get(identity, {})
        # A new Oracle snapshot invalidates an old mechanic/support review.
        if review and review.get('oracle_evidence_hash') != canonical_hash(evidence):
            raise ValueError('Stale reviewed card evidence: ' + identity)
        rows.append({'oracle_id': identity, 'published_names': sorted(names[identity]),
            'oracle_evidence': evidence, 'oracle_evidence_hash': canonical_hash(evidence),
            'snapshot_legacy_legality': card.get('legalities', {}).get('legacy'),
            'historical_legality': 'unverified',
            'candidate_uses': {key: sorted(value) for key, value in uses_row.items()},
            'release_membership': 'pending scope reconciliation',
            'mechanics': review.get('mechanics', []), 'mechanic_review': 'reviewed' if review else 'pending',
            'tests': review.get('tests', []), 'implementation': review.get('implementation', 'unsupported'),
            'validation': review.get('validation', 'unverified'),
            'remaining_interactions': review.get('remaining_interactions', [])})
    references = sorted({edge['target'] for edge in catalog['reference_edges'] if edge['source'] in uses} - uses.keys())
    return {'schema': 1, 'scope': 'All normalized candidate variants, including unresolved/excluded taxonomy; release pool remains unfrozen',
        'complete_all_variants': False, 'whole_card_support_certified': False,
        'cards': rows, 'referenced_metadata_only': references,
        'semantic_reference_review': 'pending',
        'normalization_failures': union['normalization_failures']}


def main():
    inputs = {name: ROOT / path for name, path in {
        'union': 'data/corpus/normalized-union.json', 'catalog': 'data/oracle/bulk-catalog.json'}.items()}
    raw = {name: path.read_bytes() for name, path in inputs.items()}
    review_path = ROOT / 'data/card-mechanic-reviews.json'
    reviews = json.loads(review_path.read_text()) if review_path.exists() else {}
    result = build(*(json.loads(raw[name]) for name in ('union', 'catalog')), reviewed=reviews)
    if review_path.exists():
        inputs['reviews'] = review_path
        raw['reviews'] = review_path.read_bytes()
    import hashlib
    result['input_hashes'] = {str(inputs[name].relative_to(ROOT)): hashlib.sha256(data).hexdigest() for name, data in raw.items()}
    atomic_json(ROOT / 'data/card-matrix.json', result)
    print(json.dumps({'candidate_identities': len(result['cards']), 'reference_identities': len(result['referenced_metadata_only']),
                      'reviewed_cards': sum(row['mechanic_review'] == 'reviewed' for row in result['cards']), 'complete_all_variants': False}))


if __name__ == '__main__':
    main()
