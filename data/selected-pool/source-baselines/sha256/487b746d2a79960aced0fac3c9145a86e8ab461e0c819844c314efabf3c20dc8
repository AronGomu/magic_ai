#!/usr/bin/env python3
"""Recover selected lists through the site's public Expand Deck widget.
The endpoint and deckId parameter are taken from the archived public application
script, not guessed alternate authentication routes. JavaScript is parsed as data
and never executed. Requests stop on any HTTP failure and reuse verified archives.
"""
from collections import Counter
from datetime import datetime
import argparse
import gzip
import json
import re
import time
from pathlib import Path
from urllib.parse import unquote, urljoin, urlparse

from bs4 import BeautifulSoup
from collect_deckscout import Archive, digest
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
BASE = 'https://www.mtggoldfish.com'


def decode_js_string(literal):
    """Decode the quoted data literal emitted by Rails escape_javascript.
    Reject executable expressions and unknown escape sequences rather than eval.
    """
    if not re.fullmatch(r'"(?:\\.|[^"\\])*"', literal, re.S):
        raise ValueError('Expected one quoted JavaScript data string')
    text = literal[1:-1]
    result, i = [], 0
    escapes = {'n': '\n', 'r': '\r', 't': '\t', 'b': '\b', 'f': '\f', 'v': '\v',
               '"': '"', "'": "'", '\\': '\\', '/': '/', '$': '$', '`': '`'}
    while i < len(text):
        ch = text[i]
        i += 1
        if ch != '\\':
            result.append(ch)
            continue
        escape = text[i]
        i += 1
        if escape in escapes:
            result.append(escapes[escape])
        elif escape in ('u', 'x'):
            length = 4 if escape == 'u' else 2
            digits = text[i:i + length]
            if len(digits) != length or re.fullmatch('[0-9A-Fa-f]+', digits) is None:
                raise ValueError('Invalid Unicode escape')
            result.append(chr(int(digits, 16)))
            i += length
        else:
            raise ValueError('Unsupported JavaScript escape: ' + escape)
    return ''.join(result)


def parse_widget(raw, expected_id):
    script = raw.decode('utf-8')
    matches = re.findall(r'elem\.innerHTML\s*=\s*("(?:\\.|[^"\\])*")\s*;', script, re.S)
    if len(matches) != 1:
        raise ValueError('Missing or ambiguous widget HTML payload')
    html = decode_js_string(matches[0])
    soup = BeautifulSoup(html, 'html.parser')
    # Some widget templates repeat the same initializer for separate layouts.
    # Accept exact duplicate payloads, but never conflicting IDs or card text.
    payloads = sorted(set(re.findall(r"initializeDeckComponents\('[^']+', '([0-9]+)', \"([^\"]+)\"", html)))
    if len(payloads) != 1 or payloads[0][0] != expected_id:
        raise ValueError('Widget does not contain requested deck identity')
    text = unquote(payloads[0][1], errors='strict')
    cards = {'main': Counter(), 'sideboard': Counter()}
    zone = 'main'
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        if line.casefold() == 'sideboard':
            if zone == 'sideboard':
                raise ValueError('Duplicate sideboard boundary')
            zone = 'sideboard'
            continue
        match = re.fullmatch(r'(\d+) (.+)', line)
        if match is None or int(match[1]) <= 0:
            raise ValueError('Invalid card row: ' + line)
        cards[zone][match[2]] += int(match[1])
    main_count, side_count = sum(cards['main'].values()), sum(cards['sideboard'].values())
    if main_count == 0:
        raise ValueError('Empty deck payload')
    # Acquisition must preserve malformed published lists too. These are source
    # anomalies requiring reconciliation, never repaired by inventing quantities
    # and never evidence that the deck is legal to import for play.
    size_issues = []
    if main_count < 60:
        size_issues.append('Published main deck has fewer than 60 cards')
    if side_count > 15:
        size_issues.append('Published sideboard has more than 15 cards')
    info = soup.select_one('.deck-container-information')
    author = soup.select_one('.header-left .author')
    if info is None or author is None:
        raise ValueError('Missing deck provenance')
    info_text = info.get_text(' ', strip=True)
    if not re.search(r'\bFormat:\s+Legacy\b', info_text):
        raise ValueError('Not a Legacy deck')
    day = re.search(r'Deck Date:\s+([A-Za-z]+ \d{1,2}, \d{4})', info_text)
    if day is None:
        raise ValueError('Missing deck date')
    event = info.select_one('a[href^="/tournament/"]')
    archetype = info.select_one('a[href^="/archetype/"]')
    origins = [a['href'] for a in info.select('a[href]') if a['href'].startswith('https://')]
    if event is None or archetype is None or len(origins) != 1:
        raise ValueError('Missing or ambiguous event/archetype/original source')
    player = author.get_text(' ', strip=True)
    if not player.startswith('by '):
        raise ValueError('Unexpected author markup')
    return {'deck_id': expected_id, 'player': player[3:],
            'event': event.get_text(' ', strip=True), 'event_source': urljoin(BASE, event['href']),
            'event_date': datetime.strptime(day[1], '%b %d, %Y').date().isoformat(),
            'source_archetype': archetype.get_text(' ', strip=True), 'archetype_path': archetype['href'],
            'original_source': origins[0],
            'platform': 'MTGO' if urlparse(origins[0]).hostname in ('www.mtgo.com', 'mtgo.com') else 'Unverified',
            'source_deck_size': {'main': main_count, 'sideboard': side_count, 'issues': size_issues},
            'cards': {zone: dict(sorted(counts.items())) for zone, counts in cards.items()}}


def collect(limit=None):
    output = ROOT / 'data/corpus/goldfish'
    roster_path = output / 'roster.json'
    roster = json.loads(roster_path.read_text())
    if roster['failures'] or len(roster['archetypes']) != 20 or any(not (
            a['enumeration_reached_start_boundary'] or a['index_exhausted']) for a in roster['archetypes'].values()):
        raise ValueError('Incomplete roster enumeration')
    expected = {}
    for path, archetype in roster['archetypes'].items():
        for identity, row in archetype['decks'].items():
            item = expected.setdefault(identity, {'row': row, 'memberships': []})
            if item['row']['event_date'] != row['event_date'] or item['row']['player'] != row['player']:
                raise ValueError('Conflicting roster identity')
            item['memberships'].append(path)
    archive = Archive(output / 'widgets')
    archive.session.headers.update({'Accept': 'text/javascript, application/javascript, */*; q=0.01', 'X-Requested-With': 'XMLHttpRequest'})
    result = {'schema_version': 1, 'source': BASE, 'start': roster['start'], 'end': roster['end'],
              'scope': 'Published lists in the fixed date window belonging to the 20 exact selected source archetype paths',
              'roster_sha256': digest(roster_path.read_bytes()), 'expected_decks': len(expected),
              'roster_enumeration_complete': True, 'complete_all_variants': False,
              'as_of_original_capture_verified': False, 'deck_contents_complete': False,
              'decks': {}, 'failures': [], 'source_anomalies': {}}
    def save():
        # Partial acquisition is kept outside the normalized-union input glob.
        atomic_json(output / 'deck-acquisition.json', result)
    for identity, expected_row in sorted(expected.items()):
        if limit is not None and len(result['decks']) >= limit:
            break
        url = BASE + '/widgets/deck/js?deckId=' + identity
        key = digest(url.encode())
        try:
            if not (archive.root / (key + '.json')).exists():
                time.sleep(.8)
            _, meta = archive.get(url)
            raw = gzip.decompress((archive.root / (key + '.html.gz')).read_bytes())
            deck = parse_widget(raw, identity)
            row = expected_row['row']
            if any(deck[key] != row[key] for key in ('event_date', 'player', 'event_source')):
                raise ValueError('Widget provenance disagrees with roster')
            deck.update({'source': BASE + '/deck/' + identity, 'source_sha256': meta['sha256'],
                         'widget_source': url, 'captured_at': meta['captured_at'],
                         'roster_memberships': expected_row['memberships'],
                         'membership_consistent': deck['archetype_path'] in expected_row['memberships']})
            result['decks'][identity] = deck
            if deck['source_deck_size']['issues']:
                result['source_anomalies'][identity] = deck['source_deck_size']
            if len(result['decks']) % 25 == 0:
                print(len(result['decks']), '/', len(expected), flush=True)
            save()
        except Exception as exc:
            result['failures'].append({'source': url, 'error': str(exc)})
            save()
            raise
    result['deck_contents_complete'] = len(result['decks']) == len(expected)
    save()
    # Publication as a normalizer input requires a complete, consistent run.
    if result['deck_contents_complete'] and not result['failures']:
        atomic_json(output / 'inventory.json', result)
    print(json.dumps({'recovered': len(result['decks']), 'expected': len(expected),
                      'deck_contents_complete': result['deck_contents_complete']}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--limit', type=int, help='Bound a development parser probe; never claims complete acquisition')
    args = parser.parse_args()
    collect(args.limit)
