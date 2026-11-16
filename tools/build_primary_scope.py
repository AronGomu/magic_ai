#!/usr/bin/env python3
"""Link exact primary memberships to normalized variants and mechanic-review work.
This inventories recovered source membership; it does not freeze release scope.
"""
import hashlib
import json
from collections import defaultdict
from pathlib import Path
from build_corpus import canonical_hash, normalize_deck
from normalize_oracle import atomic_json
ROOT = Path(__file__).resolve().parents[1]


def build(inventory, catalog, ranking):
    if not inventory.get('deck_contents_complete') or inventory.get('expected_decks') != len(inventory['decks']):
        raise ValueError('Primary acquisition is incomplete')
    archetypes = {row['path']: {'name': row['archetype'], 'decks': [], 'variants': set(), 'cards': set()}
                  for row in ranking['archetypes']}
    variants = {}
    cards = defaultdict(lambda: {'decks': [], 'archetypes': set(), 'zones': set()})
    review = []
    for deck_id, deck in sorted(inventory['decks'].items()):
        path = deck['archetype_path']
        if path not in archetypes or not deck['membership_consistent'] or path not in deck['roster_memberships']:
            raise ValueError('Unverified exact primary membership: ' + deck_id)
        if not inventory['start'] <= deck['event_date'] <= inventory['end']:
            raise ValueError('Out-of-window primary deck: ' + deck_id)
        normalized = normalize_deck(deck['cards'], catalog['names'])
        variant_id = canonical_hash(normalized)
        variants.setdefault(variant_id, {'cards': normalized, 'decks': []})['decks'].append(deck_id)
        row = archetypes[path]
        row['decks'].append(deck_id)
        row['variants'].add(variant_id)
        for zone, counts in normalized.items():
            for identity in counts:
                if identity not in catalog['objects']:
                    raise ValueError('Missing Oracle object: ' + identity)
                row['cards'].add(identity)
                cards[identity]['decks'].append(deck_id)
                cards[identity]['archetypes'].add(path)
                cards[identity]['zones'].add(zone)
        main = sum(normalized['main'].values())
        side = sum(normalized['sideboard'].values())
        if main < 60 or side > 15:
            review.append({'deck_id': deck_id, 'source': deck['source'], 'reason': 'deck size', 'main': main, 'sideboard': side})
    for row in archetypes.values():
        for key in ('variants', 'cards'):
            row[key] = sorted(row[key])
    card_rows = {}
    for identity, use in sorted(cards.items()):
        card = catalog['objects'][identity]
        card_rows[identity] = {'name': card['name'], 'decks': sorted(set(use['decks'])),
            'archetypes': sorted(use['archetypes']), 'zones': sorted(use['zones']),
            'oracle_evidence_hash': canonical_hash(card),
            'mechanic_review': 'pending', 'whole_card_validation': 'unverified'}
    return {'schema': 1, 'scope': 'Exact recovered primary-source archetype membership only',
            'complete_all_variants': False, 'historical_legality_verified': False,
            'original_capture_availability_verified': False,
            'event_identity_review': 'pending', 'archetypes': archetypes,
            'variants': variants, 'cards': card_rows, 'source_review': review,
            'remaining_gates': ['ranking window and original-capture availability', 'event identities and platform',
                'historical legality', 'published anomalies', 'semantic dependencies', 'mechanic and test review']}


def main():
    paths = ['data/corpus/goldfish/inventory.json', 'data/oracle/bulk-catalog.json',
             'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/archetypes.json']
    raw = [(ROOT / path).read_bytes() for path in paths]
    result = build(*(json.loads(data) for data in raw))
    result['input_hashes'] = {path: hashlib.sha256(data).hexdigest() for path, data in zip(paths, raw)}
    result['builder_sha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    atomic_json(ROOT / 'data/corpus/primary-scope.json', result)
    print(json.dumps({'archetypes': len(result['archetypes']), 'variants': len(result['variants']),
                      'cards': len(result['cards']), 'source_review': len(result['source_review'])}))

if __name__ == '__main__':
    main()
