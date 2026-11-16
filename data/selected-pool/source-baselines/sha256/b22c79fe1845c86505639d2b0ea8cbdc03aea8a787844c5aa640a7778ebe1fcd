#!/usr/bin/env python3
"""Offline audit of acquired widgets, exact roster identities and provenance.
A successful audit proves fidelity of archived acquisition, not historical
publication availability, deck legality or complete release scope.
"""
import argparse
import gzip
import json
from pathlib import Path
from collect_deckscout import digest
from collect_goldfish_decks import parse_widget
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]


def audit(directory, inventory):
    roster_path = directory / 'roster.json'
    roster_raw = roster_path.read_bytes()
    roster = json.loads(roster_raw)
    if digest(roster_raw) != inventory['roster_sha256']:
        raise ValueError('Roster hash mismatch')
    expected = {}
    for path, archetype in roster['archetypes'].items():
        for identity, row in archetype['decks'].items():
            item = expected.setdefault(identity, {'row': row, 'memberships': []})
            if any(item['row'][key] != row[key] for key in ('event_date', 'player', 'event_source')):
                raise ValueError('Conflicting roster identity: ' + identity)
            item['memberships'].append(path)
    if inventory['expected_decks'] != len(expected):
        raise ValueError('Expected roster count mismatch')
    checked = []
    anomalies = {}
    for identity, deck in sorted(inventory['decks'].items()):
        if identity not in expected:
            raise ValueError('Unlisted deck identity: ' + identity)
        url = 'https://www.mtggoldfish.com/widgets/deck/js?deckId=' + identity
        key = digest(url.encode())
        meta_path = directory / 'widgets' / (key + '.json')
        body_path = directory / 'widgets' / (key + '.html.gz')
        meta = json.loads(meta_path.read_text())
        raw = gzip.decompress(body_path.read_bytes())
        if meta['status'] != 200 or meta['url'] != url or digest(raw) != meta['sha256']:
            raise ValueError('Invalid widget archive: ' + identity)
        if deck['source_sha256'] != meta['sha256'] or deck['widget_source'] != url:
            raise ValueError('Widget evidence mismatch: ' + identity)
        if deck['captured_at'] != meta['captured_at']:
            raise ValueError('Retrieval timestamp mismatch: ' + identity)
        parsed = parse_widget(raw, identity)
        for field, value in parsed.items():
            if deck.get(field) != value:
                raise ValueError('Reparsed field mismatch: ' + identity + ':' + field)
        row = expected[identity]['row']
        if any(parsed[key] != row[key] for key in ('event_date', 'player', 'event_source')):
            raise ValueError('Roster provenance mismatch: ' + identity)
        if deck['roster_memberships'] != expected[identity]['memberships']:
            raise ValueError('Exact archetype membership mismatch: ' + identity)
        if deck['membership_consistent'] != (parsed['archetype_path'] in deck['roster_memberships']):
            raise ValueError('Membership flag mismatch: ' + identity)
        if not inventory['start'] <= parsed['event_date'] <= inventory['end']:
            raise ValueError('Date outside frozen window: ' + identity)
        if parsed['source_deck_size']['issues']:
            anomalies[identity] = parsed['source_deck_size']
        checked.append({'deck_id': identity, 'response_sha256': meta['sha256']})
    if anomalies != inventory['source_anomalies']:
        raise ValueError('Source anomaly queue mismatch')
    complete = len(checked) == len(expected) and not inventory['failures']
    if inventory['deck_contents_complete'] != complete:
        raise ValueError('Acquisition completeness flag mismatch')
    return {'schema': 1, 'scope': 'Offline archive and roster fidelity only',
            'expected': len(expected), 'checked': len(checked), 'acquisition_complete': complete,
            'complete_all_variants': False, 'source_anomalies': anomalies,
            'checked_responses': checked}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--partial', action='store_true', help='Audit current checkpoint without certifying full acquisition')
    args = parser.parse_args()
    directory = ROOT / 'data/corpus/goldfish'
    path = directory / ('deck-acquisition.json' if args.partial else 'inventory.json')
    raw = path.read_bytes()
    result = audit(directory, json.loads(raw))
    result['inventory_sha256'] = digest(raw)
    result['auditor_sha256'] = digest(Path(__file__).read_bytes())
    atomic_json(ROOT / 'artifacts' / ('goldfish-partial-audit.json' if args.partial else 'goldfish-audit.json'), result)
    print(json.dumps({k: v for k, v in result.items() if k not in ('checked_responses', 'source_anomalies')}))


if __name__ == '__main__':
    main()
